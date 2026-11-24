# Deployment

## Prod-Deploy via `shifty-nix`

Shifty wird als NixOS-Modul deployed. Das Nachbar-Repo `shifty-nix`
enthält:

- Die Systemd-Service-Definition für das Backend.
- Die statische Ausliefung des Dioxus-WASM-Bundles.
- Die Nix-Pin auf die zu deployende Backend-Commit-Version.

**Deploy selbst ist manuell.** `/release-version` bereitet den Release
vor (Tag, Nix-Pin), das eigentliche `nixos-rebuild switch` auf dem
Server macht der User selbst.

## Release-Fluss (`/release-version`)

Der Skill:

1. Leitet die SemVer-Version aus dem GSD-Milestone
   (`.planning/STATE.md`) und existierenden Git-Tags ab.
2. Fragt Bestätigung.
3. Generiert Release Notes aus den Commits seit dem letzten Tag.
4. Ruft `./update_versions.sh` mit den Notes als Annotated-Tag-Message.
5. Updated und taggt den Deploy-Pin in `../shifty-nix`.

**Was NICHT passiert:** Push auf den Server. Das machst du.

## Build-Gate: `cargo build` ist kein Deploy-Gate

Dev-Shell und Nix-Paketbau sind zwei verschiedene Umgebungen. Beim
Dependency-Update 2026-11/12 waren drei Unterschiede relevant -- alle drei sind
in `cargo build`/`cargo test`/`cargo clippy` **grün** und erst im
`nix build` aufgefallen:

| Unterschied | Symptom im `nix build` | Festgenagelt in |
| --- | --- | --- |
| nixpkgs' `cargo-setup-hook` exportiert für jeden Rust-Build `AWS_LC_SYS_USE_SYSTEM=1`, die Dev-Shell nicht. reqwest 0.13 benutzt aws-lc-rs als Crypto-Provider. | `AWS_LC_SYS_USE_SYSTEM=1 requires a system-installed AWS-LC, but none was found.` | `aws-lc` in den `buildInputs` von `default.nix`, gefunden über die mitgelieferte `aws-lc.pc` |
| Die Sandbox hat keinen System-Trust-Store. reqwest 0.13 holt die Root-Zertifikate über `rustls-platform-verifier` aus dem System statt als `webpki-roots` aus dem Binary. | `No CA certificates were loaded from the system` -- schon `ClientBuilder::build()` scheitert, trifft die WebDAV-Tests | `SSL_CERT_FILE` aus `cacert` in `default.nix` |
| Die Sandbox hat keine Zeitzonendatenbank. jiff (via `tera-contrib`) liest sie unter Linux aus dem Dateisystem; ohne sie ist auch UTC unauffindbar. | `Unknown timezone: UTC` beim Rendern von `now()` mit dem `date`-Filter | `jiff` mit `tzdb-bundle-always` in `service_impl/Cargo.toml` -- die Datenbank wandert ins Binary |

**Regel:** Vor einem Release oder einem Test-Deploy mindestens einmal
`nix build .#backend-oidc` und `nix build .#frontend` laufen lassen. Das ist
der Pfad, den `shifty-nix` auch benutzt, und er führt `cargo clippy --deny
warnings` sowie die gesamte Test-Suite in der Sandbox aus.

Der dritte Punkt war mehr als ein Sandbox-Thema: ein schlanker Container ohne
tzdata hätte denselben Fehler zur **Laufzeit** produziert, und zwar in
Nutzer-Templates, die `now()` benutzen. Tera 1 hatte die Eigenschaft nicht,
weil chrono UTC fest eingebaut hat.

**Nix sieht nur git-getrackte Dateien.** Ein Build aus einem schmutzigen
Arbeitsbaum lässt neue, noch nicht committete Dateien weg und scheitert dann
an fehlenden Modulen. Vor dem Build committen.

## Versionierung — SemVer ab v2.0

Historie:

- **v1.x — v2.x:** SemVer. MAJOR.MINOR aus GSD-Milestone, PATCH aus
  Git-Tags.
- **CalVer `v2026.x`:** Eingefrorene Insel — nicht umbenennen, weil
  `shifty-nix` diese Tag-Namen pinnt.
- **GSD-Auto-Tag:** Deaktiviert (`git.create_tag = false`). Releases
  ausschließlich via `/release-version`.

## Feature-Flags im Build

- **`mock_auth`:** Development. Fest verdrahteter Admin-User.
- **`oidc`:** Production. OpenID Connect gegen externen IdP.

Genau eine der beiden Auth-Flags ist beim Build aktiv.

- **`local_logging`:** Text-Logging, für Dev/Local.
- **`json_logging`:** Strukturiertes JSON-Logging, für Prod.

## Prod-Startup-Prüfliste

Wenn ein neues Deployment ausgerollt wird:

1. **Migrations gelaufen?** — `sqlx migrate run` gegen die Prod-DB.
2. **`.sqlx/`-Cache passend?** — Wenn CI grün war, ja.
3. **OIDC-Config aktuell?** — Client-ID / Secret / Redirect-URI.
4. **Feature-Flags korrekt?** — `oidc`, `json_logging`.
5. **Backup vorher gemacht?** — SQLite-DB-Datei sichern.
6. **Nach Deploy:** Login-Flow testen, ein Report öffnen.

## Rollback

Bei kaputtem Deploy:

1. `../shifty-nix`-Pin zurück auf den letzten funktionierenden Commit.
2. `nixos-rebuild switch` auf dem Server.
3. Datenbank-Rollback: **Nur wenn Migration rückwärts-kompatibel.**
   Sonst DB aus Backup wiederherstellen.

**Wichtig:** SQLx-Migrations haben in Shifty kein down-Skript. Rückwärts
funktioniert nur bei rein additiven Änderungen. Bei Schema-Änderungen,
die alte Software nicht mehr lesen kann: aus Backup.

## Monitoring

**[Zu prüfen]** — was ist in Prod eingerichtet? Log-Aggregation,
Health-Check-Endpoint, Alerting?

## Verwandte Randfälle

Siehe [`../domain/edge-cases.md#10-migrations--sqlx-offline-cache`](../domain/edge-cases.md#10-migrations--sqlx-offline-cache)
für Deploy-relevante Kanten.
