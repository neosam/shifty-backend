{ pkgs ? <nixpkgs>, features ? ["mock_auth"], ... }:
let
  #specificPkgs = import (builtins.fetchTarball {
  #  url = "https://github.com/NixOS/nixpkgs/archive/b024ced1aac25639f8ca8fdfc2f8c4fbd66c48ef.tar.gz";
  #  sha256 = "sha256:09dahi81cn02gnzsc8a00n945dxc18656ar0ffx5vgxjj1nhgsvy";
  #}) {};
  specificPkgs = pkgs;
  src = ./.;
  rustPlatform = specificPkgs.rustPlatform;
in
  rustPlatform.buildRustPackage {
    pname = "shifty-service";
    version = "2.7.2-dev";
    src = src;
    nativeBuildInputs = with specificPkgs; [curl pkg-config openssl clippy];
    # `aws-lc` ab Dependency-Update 2026-11-20: reqwest 0.13 benutzt Rustls mit
    # aws-lc-rs als Crypto-Provider (vorher ring). nixpkgs' cargo-setup-hook
    # exportiert fuer JEDEN Rust-Build `AWS_LC_SYS_USE_SYSTEM=1` und erwartet
    # deshalb eine System-Installation von AWS-LC in den buildInputs --
    # `aws-lc-sys` findet sie ueber die mitgelieferte `aws-lc.pc` (pkg-config
    # steht schon oben). Fehlt das Paket, greift die Fallback-Suche nach
    # `OPENSSL_DIR` und bricht ab:
    #   AWS_LC_SYS_USE_SYSTEM=1 requires a system-installed AWS-LC, but none was found.
    # ACHTUNG: In der Dev-Shell laeuft dieser Hook NICHT, dort baut aws-lc-sys
    # aus dem Quellcode. `cargo build`/`cargo test` sind hier also kein Gate --
    # das faellt erst in `nix build .#backend-oidc` auf, also erst im Deploy-Pfad.
    buildInputs = with specificPkgs; [sqlite openssl aws-lc];
    # reqwest 0.13 holt die Root-Zertifikate nicht mehr aus mitgelieferten
    # webpki-roots, sondern ueber `rustls-platform-verifier` aus dem
    # System-Trust-Store. Im Nix-Sandbox-Build gibt es keinen, und schon
    # `ClientBuilder::build()` scheitert mit "No CA certificates were loaded
    # from the system" -- das trifft die WebDAV-Tests, die einen Client gegen
    # einen Mock-Server bauen. In Produktion liefert NixOS
    # `/etc/ssl/certs/ca-certificates.crt`; hier reicht `cacert` fuer die
    # Check-Phase.
    SSL_CERT_FILE = "${specificPkgs.cacert}/etc/ssl/certs/ca-bundle.crt";
    buildFeatures = features;
    buildNoDefaultFeatures = true;
    SQLX_OFFLINE = "true";

    #preBuild = ''
    #  ${specificPkgs.clippy}/bin/cargo-clippy -- --deny warnings
    #'';
    preBuild = ''
      cargo clippy -- --deny warnings
    '';

#    postInstall = ''
#  cp -r $src/migrations $out/
#
#  # Create the start script
#  echo "#!${specificPkgs.bash}/bin/bash" > $out/bin/start.sh
#  echo "set +a" >> $out/bin/start.sh
#  echo "${specificPkgs.sqlx-cli}/bin/sqlx db setup --source $out/migrations/sqlite" >> $out/bin/start.sh
#  echo "$out/bin/inventurly" >> $out/bin/start.sh
#  chmod a+x $out/bin/start.sh

          postInstall = ''
  cp -r $src/migrations $out/

  # Create the conversion script
  echo "#!${specificPkgs.bash}/bin/bash" > $out/bin/convert_durations.sh
  echo "${specificPkgs.gawk}/bin/awk '{
    while (match(\$0, /[0-9]+(\\.[0-9]+)?(ns|µs|ms|s)/)) {
      start = RSTART
      len = RLENGTH
      match_str = substr(\$0, start, len)
      unit = substr(match_str, length(match_str) - length(\"ns\") + 1)
      num = substr(match_str, 1, length(match_str) - length(unit))
      nanoseconds = num
      if (unit == \"ns\") {
        nanoseconds = num
      } else if (unit == \"µs\") {
        nanoseconds = num * 1000
      } else if (unit == \"ms\") {
        nanoseconds = num * 1000000
      } else if (unit == \"s\") {
        nanoseconds = num * 1000000000
      }
      \$0 = substr(\$0, 1, start - 1) nanoseconds substr(\$0, start + len)
    }
    print
  }'" >> $out/bin/convert_durations.sh
  chmod a+x $out/bin/convert_durations.sh

  # Create the start script
  echo "#!${specificPkgs.bash}/bin/bash" > $out/bin/start.sh
  echo "set +a" >> $out/bin/start.sh
  echo "${specificPkgs.sqlx-cli}/bin/sqlx db setup --source $out/migrations/sqlite" >> $out/bin/start.sh
  echo "$out/bin/shifty_bin | $out/bin/convert_durations.sh" >> $out/bin/start.sh
  chmod a+x $out/bin/start.sh
  '';


    cargoLock = {
      lockFile = ./Cargo.lock;
    };
  }
