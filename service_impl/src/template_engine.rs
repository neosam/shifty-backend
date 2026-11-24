//! Zentrale Konstruktion der beiden Template-Engines.
//!
//! Beide Report-Services (`block_report`, `billing_period_report`) rendern
//! Templates, die **Nutzer in der Datenbank** pflegen (Tabelle `text_template`).
//! Die Engine-Instanz darf deshalb nicht pro Aufrufstelle anders aussehen,
//! sonst rendert dasselbe Template je nach Report unterschiedlich.
//!
//! ## Warum dieses Modul existiert (Engine-Major-Update 2026-12-02)
//!
//! Tera 2 hat die Filter, die Extra-Abhaengigkeiten brauchen, in das Crate
//! `tera-contrib` ausgelagert und einige Filter entfernt oder umbenannt. Ohne
//! Gegenmassnahme waeren damit alle Nutzer-Templates gebrochen, die
//! `date`, `filter`, `map`, `concat`, `slice`, `slugify` oder
//! `filesizeformat` benutzen — und zwar unsichtbar, weil die Templates in der
//! DB liegen und von keinem Test im Repo erfasst werden.
//!
//! [`tera_engine`] registriert deshalb die Filtermenge von Tera 1.20 wieder:
//! die ausgelagerten Filter aus `tera-contrib` unter ihrem alten Namen, und
//! die geloeschten Filter als eigene Implementierung in diesem Modul.
//!
//! **Nicht** kompensierbar ist alles, was in der Sprache selbst sitzt. Am
//! haeufigsten treffen:
//!
//! 1. Eine undefinierte Variable ist jetzt ein Render-Fehler statt leerer Text.
//!    Workaround im Template: `{{ hey or "" }}` bzw. `{{ a?.b }}`.
//! 2. Makros (`{% macro %}`) sind entfernt und durch `{% component %}` ersetzt.
//! 3. `{{ vec.0 }}` muss `{{ vec[0] }}` werden, und Tests nehmen nur noch
//!    Keyword-Argumente (`is divisible_by(divisor=3)`).
//!
//! Die vollstaendige Liste — inklusive der Faelle, in denen ein Filter zwar
//! noch da ist, aber anders rechnet (`filesizeformat` zaehlt binaer) — steht in
//! `docs/features/F10-templates-communication.md`, Abschnitt 10.

use tera::{Error, Kwargs, State, Tera, TeraResult, Value};

/// Baut eine Tera-Instanz mit der Filtermenge, die Nutzer-Templates erwarten.
///
/// Autoescaping bleibt bewusst **aus**: Tera 1 hat nur Templates mit der
/// Endung `.html`/`.htm`/`.xml` escaped, und unsere Templates werden ueber
/// `add_raw_template`/`render_str` ohne Dateinamen geladen, waren also nie
/// escaped. Reports gehen als Text, CSV und E-Mail raus, wo HTML-Escaping den
/// Inhalt verfaelschen wuerde.
pub fn tera_engine() -> Tera {
    let mut tera = Tera::default();
    register_contrib_filters(&mut tera);
    register_removed_tera1_filters(&mut tera);
    tera
}

/// Filter, die in Tera 2 nach `tera-contrib` ausgezogen sind.
///
/// Wo Tera 1 und Tera 2 verschiedene Namen benutzen, wird **beides**
/// registriert: der alte Name haelt bestehende Nutzer-Templates am Leben, der
/// neue passt zur Tera-2-Dokumentation.
fn register_contrib_filters(tera: &mut Tera) {
    // `date` + `now()`. Achtung: `{{ "now" | date(...) }}` funktioniert nicht
    // mehr, das muss `{{ now() | date(...) }}` werden — der Filter parst seinen
    // Eingabewert jetzt wirklich als Datum.
    tera.register_function("now", tera_contrib::dates::now);
    tera.register_filter("date", tera_contrib::dates::date);
    tera.register_test("before", tera_contrib::dates::is_before);
    tera.register_test("after", tera_contrib::dates::is_after);

    tera.register_filter("json_encode", tera_contrib::json::json_encode);

    tera.register_filter("urlencode", tera_contrib::urlencode::urlencode);
    tera.register_filter(
        "urlencode_strict",
        tera_contrib::urlencode::urlencode_strict,
    );

    tera.register_filter("striptags", tera_contrib::regex::striptags);
    tera.register_filter("spaceless", tera_contrib::regex::spaceless);
    tera.register_test("matching", tera_contrib::regex::Matching::default());

    // Tera 1: `slugify`, Tera 2: `slug`.
    tera.register_filter("slugify", tera_contrib::slug::slug);
    tera.register_filter("slug", tera_contrib::slug::slug);

    // Tera 1: `filesizeformat`, Tera 2: `filesize_format`.
    tera.register_filter(
        "filesizeformat",
        tera_contrib::filesize_format::filesize_format,
    );
    tera.register_filter(
        "filesize_format",
        tera_contrib::filesize_format::filesize_format,
    );

    tera.register_function("get_random", tera_contrib::rand::get_random);
}

/// Filter, die Tera 2 ersatzlos geloescht oder umbenannt hat.
fn register_removed_tera1_filters(tera: &mut Tera) {
    // `round` ueberschreibt bewusst den eingebauten Filter von Tera 2, siehe
    // Doku an [`round`].
    tera.register_filter("round", round);

    tera.register_filter("filter", filter_by_attribute);
    tera.register_filter("map", map_attribute);
    tera.register_filter("concat", concat);
    tera.register_filter("slice", slice);
    tera.register_filter("addslashes", addslashes);

    // Reine Umbenennungen in Tera 2: `as_str` -> `str`,
    // `linebreaksbr` -> `newlines_to_br`, `trim_*_matches` -> `trim_*(pat=)`.
    tera.register_filter("as_str", as_str);
    tera.register_filter("linebreaksbr", linebreaksbr);
    tera.register_filter("trim_start_matches", trim_start_matches);
    tera.register_filter("trim_end_matches", trim_end_matches);

    // Umbenannter Test: `object` -> `map`. Der Tera-1-Test `divisibleby(3)`
    // laesst sich NICHT wiederherstellen — Tests nehmen in Tera 2 nur
    // Keyword-Argumente, der positionsbasierte Aufruf parst nicht mehr.
    // Ersatz im Template: `is divisible_by(divisor=3)`.
    tera.register_test("object", is_object);
}

/// `{{ array | filter(attribute="a.b", value="x") }}`
///
/// Behaelt die Elemente, deren Attribut gleich `value` ist. Ohne `value`
/// behaelt es die Elemente, deren Attribut gesetzt und nicht `none` ist —
/// das ist das Verhalten von Tera 1.
pub(crate) fn filter_by_attribute(
    val: &[Value],
    kwargs: Kwargs,
    _: &State,
) -> TeraResult<Vec<Value>> {
    let attribute = kwargs.must_get::<&str>("attribute")?;
    let expected = kwargs.get::<Value>("value")?;

    let mut out = Vec::new();
    for item in val {
        let Some(found) = item.get_from_path(attribute) else {
            continue;
        };
        let keep = match &expected {
            Some(expected) => found == expected,
            None => !found.is_none(),
        };
        if keep {
            out.push(item.clone());
        }
    }
    Ok(out)
}

/// `{{ array | map(attribute="a.b") }}`
///
/// Zieht aus jedem Element das Attribut heraus. Fehlt es, ist das ein Fehler —
/// gleiche Haltung wie der eingebaute `sort`-Filter von Tera 2.
pub(crate) fn map_attribute(val: &[Value], kwargs: Kwargs, _: &State) -> TeraResult<Vec<Value>> {
    let attribute = kwargs.must_get::<&str>("attribute")?;

    let mut out = Vec::with_capacity(val.len());
    for (i, item) in val.iter().enumerate() {
        match item.get_from_path(attribute) {
            Some(found) => out.push(found.clone()),
            None => {
                return Err(Error::message(format!(
                    "Value at index {i} (a {}) does not have an attribute at path: {attribute}",
                    item.name()
                )));
            }
        }
    }
    Ok(out)
}

/// `{{ array | concat(with=other) }}`
///
/// `with` darf ein Array oder ein einzelner Wert sein.
pub(crate) fn concat(val: &[Value], kwargs: Kwargs, _: &State) -> TeraResult<Vec<Value>> {
    let with = kwargs.must_get::<Value>("with")?;

    let mut out = val.to_vec();
    match with.as_array() {
        Some(values) => out.extend(values.iter().cloned()),
        None => out.push(with),
    }
    Ok(out)
}

/// `{{ array | slice(start=1, end=-1) }}`
///
/// Negative Indizes zaehlen vom Ende, wie in Tera 1.
pub(crate) fn slice(val: &[Value], kwargs: Kwargs, _: &State) -> TeraResult<Vec<Value>> {
    let len = val.len() as i64;
    let resolve = |raw: i64| -> usize {
        if raw < 0 {
            (len + raw).max(0) as usize
        } else {
            (raw.min(len)) as usize
        }
    };

    let start = resolve(kwargs.get::<i64>("start")?.unwrap_or(0));
    let end = resolve(kwargs.get::<i64>("end")?.unwrap_or(len));

    if start >= end {
        return Ok(Vec::new());
    }
    Ok(val[start..end].to_vec())
}

/// `{{ value | addslashes }}` — stellt `'`, `"` und `\` einen Backslash voran.
pub(crate) fn addslashes(val: &str, _: Kwargs, _: &State) -> String {
    val.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\'', "\\'")
}

/// `{{ value | as_str }}` — in Tera 2 heisst der Filter `str`.
pub(crate) fn as_str(val: Value, _: Kwargs, _: &State) -> String {
    format!("{val}")
}

/// `{{ value | linebreaksbr }}` — in Tera 2 heisst der Filter `newlines_to_br`.
pub(crate) fn linebreaksbr(val: &str, _: Kwargs, _: &State) -> String {
    val.replace("\r\n", "<br>").replace('\n', "<br>")
}

/// `{{ value | trim_start_matches(pat="x") }}` — in Tera 2: `trim_start(pat="x")`.
pub(crate) fn trim_start_matches(val: &str, kwargs: Kwargs, _: &State) -> TeraResult<String> {
    let pat = kwargs.must_get::<&str>("pat")?;
    Ok(val.trim_start_matches(pat).to_string())
}

/// `{{ value | trim_end_matches(pat="x") }}` — in Tera 2: `trim_end(pat="x")`.
pub(crate) fn trim_end_matches(val: &str, kwargs: Kwargs, _: &State) -> TeraResult<String> {
    let pat = kwargs.must_get::<&str>("pat")?;
    Ok(val.trim_end_matches(pat).to_string())
}

/// `{% if value is object %}` — in Tera 2 heisst der Test `map`.
pub(crate) fn is_object(val: Value, _: Kwargs, _: &State) -> bool {
    val.is_map()
}

/// Baut die MiniJinja-Umgebung fuer Nutzer-Templates.
///
/// ## Warum ein eigener Formatter
///
/// MiniJinja 2.22 hat das Rendering von `none` und Booleans auf Python-Style
/// umgestellt (`None`, `True`, `False`), um Jinja2-kompatibel zu sein
/// (mitsuhiko/minijinja#913). Fuer uns ist das eine sichtbare Aenderung am
/// Report-Text: `{{ person.is_dynamic }}` wuerde `True` statt `true` liefern,
/// und die MiniJinja-Engine wuerde fuer denselben Kontext anderen Text
/// erzeugen als die Tera-Engine.
///
/// Dieses Projekt hat sich fuer **gleiches Output beider Engines** entschieden
/// (siehe Test `test_enriched_context_both_engines_identical`). Der Formatter
/// hier haelt deshalb Kleinschreibung fest; alles andere formatiert weiter der
/// Standard-Formatter von MiniJinja.
pub fn minijinja_environment<'a>() -> minijinja::Environment<'a> {
    let mut env = minijinja::Environment::new();
    env.set_formatter(|out, state, value| {
        use minijinja::value::ValueKind;
        match value.kind() {
            ValueKind::Bool => {
                out.write_str(if value.is_true() { "true" } else { "false" })?;
                Ok(())
            }
            ValueKind::None if !value.is_undefined() => {
                out.write_str("none")?;
                Ok(())
            }
            _ => minijinja::escape_formatter(out, state, value),
        }
    });
    env
}

/// `{{ number | round(precision=2, method="common") }}`
///
/// Ueberschreibt den eingebauten `round`-Filter von Tera 2 und stellt zwei
/// Dinge von Tera 1 wieder her:
///
/// 1. **Ganzzahlige Ergebnisse werden ohne `.0` ausgegeben.** Tera 2
///    formatiert Floats mit `{:?}` statt `{}` — mit der ausdruecklichen
///    Begruendung "so integral floats keep their `.0`". Fuer unsere Reports
///    heisst das `160.0 Stunden` statt `160 Stunden`, und zwar in jedem
///    bestehenden Nutzer-Template. Dieser Filter gibt deshalb einen Integer
///    zurueck, wenn das gerundete Ergebnis ganzzahlig ist.
/// 2. **`method="common"` wird wieder akzeptiert.** Das war in Tera 1 der
///    Default-Name fuer kaufmaennisches Runden; Tera 2 kennt nur noch
///    `ceil`/`floor` und bricht bei `common` mit einem Fehler ab.
///
/// Fuer rohe Floats ohne `round` (`{{ value.value_delta }}`) bleibt die
/// Aenderung bestehen — die Zahlformatierung sitzt dort im Kern der Engine und
/// ist von aussen nicht ersetzbar. Siehe
/// `docs/features/F10-templates-communication.md`.
pub(crate) fn round(val: f64, kwargs: Kwargs, _: &State) -> TeraResult<Value> {
    let method = kwargs.get::<&str>("method")?;
    let precision = kwargs.get::<i32>("precision")?.unwrap_or(0);
    let multiplier = if precision == 0 {
        1.0
    } else {
        10.0_f64.powi(precision)
    };

    let rounded = match method {
        None | Some("common") => (multiplier * val).round() / multiplier,
        Some("ceil") => (multiplier * val).ceil() / multiplier,
        Some("floor") => (multiplier * val).floor() / multiplier,
        Some(method) => {
            return Err(Error::message(format!(
                "Invalid argument for `method`: {method}. \
                 Only `common`, `ceil` and `floor` are allowed."
            )));
        }
    };

    Ok(integral_as_integer(rounded))
}

/// Gibt ganzzahlige Floats als Integer zurueck, damit Tera sie ohne `.0`
/// ausgibt. Sehr grosse Werte bleiben Float, weil `as i64` dort nicht mehr
/// verlustfrei ist.
fn integral_as_integer(val: f64) -> Value {
    const MAX_EXACT: f64 = 9_007_199_254_740_992.0; // 2^53
    if val.fract() == 0.0 && val.abs() < MAX_EXACT {
        Value::from(val as i64)
    } else {
        Value::from(val)
    }
}

/// Wandelt ganzzahlige Floats rekursiv in Integer um — fuer den
/// **Tera-Render-Pfad**.
///
/// Tera 2 formatiert Floats mit `{:?}`, damit ganzzahlige Werte ihr `.0`
/// behalten. In Tera 1 kam dort `{}` zum Einsatz, also `160` statt `160.0`.
/// Weil alle unsere Stundenwerte als `f32` im Kontext liegen, wuerde sonst
/// jede Zahl in jedem bestehenden Nutzer-Template anders aussehen — auch die,
/// die ohne `round`-Filter direkt ausgegeben wird (`{{ value.value_delta }}`).
///
/// Vergleiche bleiben davon unberuehrt: Tera vergleicht Zahlen ueber die
/// Varianten hinweg numerisch (`cmp_f64_to_number`), `{% if x > 100 %}` und
/// `{% if x == 160.0 %}` verhalten sich also unveraendert. Was sich aendert,
/// sind die Typ-Tests: `{% if x is float %}` ist fuer einen ganzzahligen Wert
/// jetzt falsch, `is integer` wahr.
///
/// **Nur fuer Tera.** MiniJinja hat ganzzahlige Floats immer schon mit `.0`
/// ausgegeben (siehe Test `test_custom_extra_hours_key_format_in_values_map`,
/// der `8.0` erwartet); dort bleibt der Kontext deshalb unangetastet.
pub fn normalize_integral_floats(value: serde_json::Value) -> serde_json::Value {
    use serde_json::Value as Json;

    match value {
        Json::Number(number) => match number.as_f64() {
            Some(float) if float.fract() == 0.0 && float.abs() < 9_007_199_254_740_992.0 => {
                Json::Number((float as i64).into())
            }
            _ => Json::Number(number),
        },
        Json::Array(items) => {
            Json::Array(items.into_iter().map(normalize_integral_floats).collect())
        }
        Json::Object(fields) => Json::Object(
            fields
                .into_iter()
                .map(|(key, value)| (key, normalize_integral_floats(value)))
                .collect(),
        ),
        other => other,
    }
}
