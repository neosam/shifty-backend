//! Tests fuer die Kompatibilitaetsschicht der Template-Engines.
//!
//! Diese Tests sind der Ersatz dafuer, dass die echten Templates in der
//! Datenbank liegen (Tabelle `text_template`) und von keinem Test im Repo
//! erfasst werden. Sie halten fest, was ein Nutzer-Template nach dem
//! Engine-Major-Update 2026-12-02 weiterhin darf — und was sich bewusst
//! geaendert hat.

use serde_json::json;
use tera::Context;

use crate::template_engine::{minijinja_environment, normalize_integral_floats, tera_engine};

/// Rendert ein Template mit der produktiven Tera-Instanz.
fn render(template: &str, context: &Context) -> Result<String, tera::Error> {
    tera_engine().render_str(template, context, false)
}

/// Rendert ein Template ohne Kontext.
fn render_bare(template: &str) -> Result<String, tera::Error> {
    render(template, &Context::new())
}

fn context_from(value: serde_json::Value) -> Context {
    Context::from_serialize(&value).expect("context")
}

// ─── Zahlformatierung ──────────────────────────────────────────────────────
//
// Tera 2 formatiert Floats mit `{:?}`, damit ganzzahlige Werte ihr `.0`
// behalten. Tera 1 gab `160` aus. Beides zusammen — der eigene `round`-Filter
// und `normalize_integral_floats` — stellt die alte Ausgabe wieder her.

#[test]
fn round_renders_integral_result_without_decimal() {
    assert_eq!(
        render_bare("{{ 160.0 | round }}").unwrap(),
        "160",
        "ganzzahliges round-Ergebnis muss ohne .0 rauskommen, wie in Tera 1"
    );
    assert_eq!(render_bare("{{ 160.4 | round }}").unwrap(), "160");
    assert_eq!(render_bare("{{ 160.6 | round }}").unwrap(), "161");
}

#[test]
fn round_keeps_fractional_result() {
    assert_eq!(
        render_bare("{{ 160.456 | round(precision=2) }}").unwrap(),
        "160.46"
    );
    assert_eq!(
        render_bare("{{ 7.5 | round(precision=1) }}").unwrap(),
        "7.5"
    );
}

#[test]
fn round_accepts_tera1_method_common() {
    // Tera 2 kennt nur `ceil`/`floor` und wuerde bei `common` abbrechen.
    assert_eq!(
        render_bare(r#"{{ 160.4 | round(method="common") }}"#).unwrap(),
        "160"
    );
}

#[test]
fn round_supports_ceil_and_floor() {
    assert_eq!(
        render_bare(r#"{{ 160.2 | round(method="ceil") }}"#).unwrap(),
        "161"
    );
    assert_eq!(
        render_bare(r#"{{ 160.8 | round(method="floor") }}"#).unwrap(),
        "160"
    );
}

#[test]
fn round_rejects_unknown_method() {
    let error = render_bare(r#"{{ 1.0 | round(method="nope") }}"#).unwrap_err();
    assert!(
        format!("{error:#}").contains("nope"),
        "Fehlermeldung soll die ungueltige Methode nennen: {error:#}"
    );
}

#[test]
fn normalize_integral_floats_converts_nested_values() {
    let normalized = normalize_integral_floats(json!({
        "hours": 160.0,
        "fraction": 7.5,
        "nested": [{ "delta": -8.0 }],
    }));

    assert_eq!(normalized["hours"], json!(160));
    assert_eq!(normalized["fraction"], json!(7.5));
    assert_eq!(normalized["nested"][0]["delta"], json!(-8));
}

#[test]
fn integral_context_floats_render_without_decimal() {
    let context = context_from(normalize_integral_floats(json!({ "hours": 160.0 })));
    assert_eq!(
        render("{{ hours }}h", &context).unwrap(),
        "160h",
        "rohe Stundenwerte muessen weiter ohne .0 rauskommen"
    );
}

#[test]
fn normalized_numbers_still_compare_numerically() {
    let context = context_from(normalize_integral_floats(json!({ "hours": 160.0 })));
    assert_eq!(render("{{ hours > 100 }}", &context).unwrap(), "true");
    assert_eq!(render("{{ hours == 160.0 }}", &context).unwrap(), "true");
    assert_eq!(render("{{ hours < 160.5 }}", &context).unwrap(), "true");
}

// ─── Filter, die Tera 2 geloescht hat ─────────────────────────────────────

#[test]
fn filter_by_attribute_keeps_matching_entries() {
    let context = context_from(json!({
        "blocks": [
            { "day": "Monday", "name": "a" },
            { "day": "Tuesday", "name": "b" },
            { "day": "Monday", "name": "c" },
        ]
    }));

    let rendered = render(
        r#"{% set monday = blocks | filter(attribute="day", value="Monday") %}{{ monday | length }}"#,
        &context,
    )
    .unwrap();
    assert_eq!(rendered, "2");
}

#[test]
fn filter_by_attribute_without_value_keeps_non_null() {
    let context = context_from(json!({
        "blocks": [
            { "name": "a" },
            { "name": null },
            { "other": "x" },
        ]
    }));

    let rendered = render(
        r#"{{ blocks | filter(attribute="name") | length }}"#,
        &context,
    )
    .unwrap();
    assert_eq!(rendered, "1", "null und fehlendes Attribut fallen raus");
}

#[test]
fn filter_by_attribute_supports_nested_path() {
    let context = context_from(json!({
        "rows": [
            { "person": { "name": "Vera" } },
            { "person": { "name": "Kai" } },
        ]
    }));

    let rendered = render(
        r#"{{ rows | filter(attribute="person.name", value="Vera") | length }}"#,
        &context,
    )
    .unwrap();
    assert_eq!(rendered, "1");
}

#[test]
fn map_attribute_extracts_values() {
    let context = context_from(json!({
        "rows": [{ "name": "Vera" }, { "name": "Kai" }]
    }));

    let rendered = render(
        r#"{{ rows | map(attribute="name") | join(sep=", ") }}"#,
        &context,
    )
    .unwrap();
    assert_eq!(rendered, "Vera, Kai");
}

#[test]
fn map_attribute_errors_on_missing_attribute() {
    let context = context_from(json!({ "rows": [{ "name": "Vera" }, { "other": 1 }] }));
    let error = render(r#"{{ rows | map(attribute="name") }}"#, &context).unwrap_err();
    assert!(
        format!("{error:#}").contains("name"),
        "Fehlermeldung soll das fehlende Attribut nennen: {error:#}"
    );
}

#[test]
fn concat_appends_array_and_scalar() {
    let context = context_from(json!({ "a": [1, 2], "b": [3] }));

    assert_eq!(
        render("{{ a | concat(with=b) | length }}", &context).unwrap(),
        "3"
    );
    assert_eq!(
        render("{{ a | concat(with=9) | length }}", &context).unwrap(),
        "3"
    );
}

#[test]
fn slice_supports_negative_indices() {
    let context = context_from(json!({ "items": [1, 2, 3, 4, 5] }));

    assert_eq!(
        render("{{ items | slice(start=1, end=3) | length }}", &context).unwrap(),
        "2"
    );
    assert_eq!(
        render("{{ items | slice(start=-2) | length }}", &context).unwrap(),
        "2"
    );
    assert_eq!(
        render("{{ items | slice(start=3, end=1) | length }}", &context).unwrap(),
        "0",
        "leeres Ergebnis statt Panik, wenn start hinter end liegt"
    );
}

// ─── Umbenannte Filter und Tests ──────────────────────────────────────────

#[test]
fn renamed_tera1_filters_still_work() {
    assert_eq!(render_bare(r#"{{ "a'b" | addslashes }}"#).unwrap(), "a\\'b");
    assert_eq!(render_bare("{{ 42 | as_str }}").unwrap(), "42");
    assert_eq!(
        render_bare(
            r#"{{ "a
b" | linebreaksbr }}"#
        )
        .unwrap(),
        "a<br>b"
    );
    assert_eq!(
        render_bare(r#"{{ "xxabxx" | trim_start_matches(pat="x") }}"#).unwrap(),
        "abxx"
    );
    assert_eq!(
        render_bare(r#"{{ "xxabxx" | trim_end_matches(pat="x") }}"#).unwrap(),
        "xxab"
    );
}

#[test]
fn object_test_still_works() {
    let context = context_from(json!({ "map": { "a": 1 }, "list": [1] }));
    assert_eq!(
        render("{% if map is object %}yes{% endif %}", &context).unwrap(),
        "yes"
    );
    assert_eq!(
        render(
            "{% if list is object %}yes{% else %}no{% endif %}",
            &context
        )
        .unwrap(),
        "no"
    );
}

// ─── Filter, die nach tera-contrib ausgezogen sind ────────────────────────

#[test]
fn contrib_filters_are_registered_under_tera1_names() {
    assert_eq!(
        render_bare(r#"{{ "Hallo Welt" | slugify }}"#).unwrap(),
        "hallo-welt"
    );
    assert_eq!(
        render_bare(r#"{{ "<b>fett</b>" | striptags }}"#).unwrap(),
        "fett"
    );
    assert_eq!(render_bare(r#"{{ "a b" | urlencode }}"#).unwrap(), "a%20b");
    // Achtung: tera-contrib rechnet in Binaer-Einheiten ("1 KiB"), Tera 1 hat
    // dezimal gerechnet ("1.02 KB"). Der Filter ist also da, zaehlt aber
    // anders — festgehalten, damit die Abweichung dokumentiert bleibt.
    assert_eq!(render_bare("{{ 1024 | filesizeformat }}").unwrap(), "1 KiB");
    assert_eq!(
        render_bare(r#"{{ ["a"] | json_encode }}"#).unwrap(),
        r#"["a"]"#
    );
}

#[test]
fn date_filter_formats_a_date_string() {
    let context = context_from(json!({ "day": "2026-12-02" }));
    assert_eq!(
        render(r#"{{ day | date(format="%d.%m.%Y") }}"#, &context).unwrap(),
        "02.12.2026"
    );
}

#[test]
fn now_function_is_available_for_the_date_filter() {
    // Tera 1 erlaubte `{{ "now" | date(...) }}`; in Tera 2 muss der Wert ein
    // echtes Datum sein, also `{{ now() | date(...) }}`.
    let rendered = render_bare(r#"{{ now() | date(format="%Y") }}"#).unwrap();
    assert_eq!(rendered.len(), 4, "Jahreszahl erwartet, war: {rendered}");
    assert!(rendered.chars().all(|c| c.is_ascii_digit()));
}

// ─── Verhalten, das sich bewusst geaendert hat ────────────────────────────

#[test]
fn tests_require_keyword_arguments_now() {
    // Tera 1 erlaubte `is starting_with("a")`. Tera 2 nimmt fuer Tests nur
    // Keyword-Argumente — und zwar schon beim Parsen, also nicht durch einen
    // eigenen Test nachbaubar. Diese Bruchstelle hat beim Engine-Update einen
    // echten Integrationstest gerissen
    // (`shifty_bin/src/integration_test/billing_period_custom_reports.rs`).
    let error = render_bare(r#"{% if "abc" is starting_with("a") %}x{% endif %}"#).unwrap_err();
    assert!(
        !format!("{error:#}").is_empty(),
        "positionsbasiertes Test-Argument muss ein Fehler sein"
    );

    assert_eq!(
        render_bare(r#"{% if "abc" is starting_with(pat="a") %}x{% endif %}"#).unwrap(),
        "x",
        "mit Keyword-Argument muss derselbe Test laufen"
    );
}

#[test]
fn undefined_variable_is_now_an_error() {
    // Tera 1 hat an dieser Stelle leeren Text gerendert. Der Test haelt die
    // neue Semantik fest, damit sie nicht unbemerkt wieder kippt.
    let error = render_bare("Hallo {{ wer }}").unwrap_err();
    assert!(
        format!("{error:#}").contains("wer"),
        "Fehlermeldung soll die undefinierte Variable nennen: {error:#}"
    );
}

#[test]
fn undefined_variable_can_be_defaulted_in_the_template() {
    assert_eq!(
        render_bare(r#"Hallo {{ wer or "Welt" }}"#).unwrap(),
        "Hallo Welt",
        "dokumentierter Ausweg fuer Template-Autoren"
    );
}

// ─── MiniJinja ────────────────────────────────────────────────────────────

#[test]
fn minijinja_renders_booleans_lowercase() {
    let env = minijinja_environment();
    let rendered = env
        .render_str(
            "{{ a }}:{{ b }}",
            minijinja::value::Serde(json!({ "a": true, "b": false })),
        )
        .unwrap();
    assert_eq!(
        rendered, "true:false",
        "MiniJinja 2.22+ wuerde True/False schreiben; der Formatter haelt die \
         Ausgabe bei Tera"
    );
}

#[test]
fn minijinja_renders_none_lowercase() {
    let env = minijinja_environment();
    let rendered = env
        .render_str("{{ a }}", minijinja::value::Serde(json!({ "a": null })))
        .unwrap();
    assert_eq!(rendered, "none");
}

#[test]
fn minijinja_still_renders_everything_else_normally() {
    let env = minijinja_environment();
    let rendered = env
        .render_str(
            "{{ name }}/{{ n }}/{{ items | length }}",
            minijinja::value::Serde(json!({ "name": "Vera", "n": 7.5, "items": [1, 2] })),
        )
        .unwrap();
    assert_eq!(rendered, "Vera/7.5/2");
}

// ─── Die Beispiel-Templates aus docs/ ─────────────────────────────────────
//
// Die Beispiele in `docs/` sind das, was Nutzer kopieren. Vor dem
// Engine-Update hat sie nichts geprueft — zwei von ihnen benutzten einen
// Filter (`repeat`), den es in Tera 1 gar nicht gab, und `concat` mit
// positionsbasiertem Argument. Diese Tests halten die Beispiele ab jetzt
// lauffaehig.

fn docs_dir(sub: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("docs")
        .join(sub)
}

/// Der Kontext, den `block_report` an die Engine gibt.
fn block_report_context() -> Context {
    let blocks = json!([
        {
            "year": 2026,
            "week": 49,
            "sales_person_name": "Vera Verlaesslich",
            "day_of_week": "Monday",
            "from": "09:30:00.0",
            "to": "17:30:00.0",
            "date": "2026-11-30",
        },
        {
            "year": 2026,
            "week": 49,
            "sales_person_name": null,
            "day_of_week": "Wednesday",
            "from": "12:00:00.0",
            "to": "16:00:00.0",
            "date": "2026-12-02",
        }
    ]);

    context_from(json!({
        "current_week_blocks": blocks,
        "next_week_blocks": blocks,
        "week_after_next_blocks": blocks,
        "unsufficiently_booked_blocks": blocks,
        "current_week": 49,
        "current_year": 2026,
        "next_week": 50,
        "next_year": 2026,
        "week_after_next_week": 51,
        "week_after_next_year": 2026,
    }))
}

#[test]
fn documented_block_report_templates_render() {
    let dir = docs_dir("block-report-templates");
    let context = block_report_context();

    let mut checked = 0;
    for entry in std::fs::read_dir(&dir).expect("docs/block-report-templates lesbar") {
        let path = entry.expect("Verzeichniseintrag").path();
        if path.extension().and_then(|e| e.to_str()) != Some("tera") {
            continue;
        }
        let template = std::fs::read_to_string(&path).expect("Template lesbar");
        let result = render(&template, &context);
        assert!(
            result.is_ok(),
            "Beispiel-Template {} rendert nicht: {:#}",
            path.display(),
            result.unwrap_err()
        );
        checked += 1;
    }

    assert!(checked >= 7, "es wurden nur {checked} Beispiele geprueft");
}

#[test]
fn documented_billing_period_templates_parse() {
    // Diese Beispiele brauchen den vollen Abrechnungs-Kontext, den erst der
    // Service zusammenbaut. Geprueft wird deshalb die Syntax — das faengt
    // entfernte Konstrukte wie `{% macro %}` und falsche Filter-Argumente.
    let dir = docs_dir("template-examples");

    let mut checked = 0;
    for entry in std::fs::read_dir(&dir).expect("docs/template-examples lesbar") {
        let path = entry.expect("Verzeichniseintrag").path();
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        if name == "README.md" || path.is_dir() {
            continue;
        }
        let template = std::fs::read_to_string(&path).expect("Template lesbar");
        let mut tera = tera_engine();
        let result = tera.add_raw_template(name, &template);
        assert!(
            result.is_ok(),
            "Beispiel-Template {} parst nicht: {:#}",
            path.display(),
            result.unwrap_err()
        );
        checked += 1;
    }

    assert!(checked >= 3, "es wurden nur {checked} Beispiele geprueft");
}
