{
  pkgs,
  lib,
  ...
}:
pkgs.pkgsStatic.rustPlatform.buildRustPackage {
  pname = "rompom";
  version = "0.22.0";

  src = builtins.path {
    path = ../..;
    name = "rompom-source";
    filter = path: _type: let
      base = baseNameOf path;
    in
      base != "target" && base != ".git" && base != ".direnv";
  };

  cargoLock = {
    lockFile = ../../Cargo.lock;
    outputHashes = {
      "internet_archive-0.4.0" = "sha256-jdNaAOeDKvKXoKVEdkKD850rx8PHB91uMilt3tHWoU8=";
      "screenscraper-0.9.0" = "sha256-BJe0EtsfQsHCYSO33fE8cjRZe5Pi1Nn565bR1LFF+TQ=";
    };
  };

  # nixpkgs' cargo setup hook exports OPENSSL_NO_VENDOR=1, so the `vendored` feature of the
  # openssl crate is ignored here and openssl-sys must be handed an OpenSSL: the static musl
  # one from nixpkgs, found through pkg-config. Outside Nix, `vendored` still builds it from
  # source (openssl-src).
  nativeBuildInputs = [pkgs.pkgsStatic.buildPackages.pkg-config];
  buildInputs = [pkgs.pkgsStatic.openssl];

  # The release profile (opt-level, LTO, codegen-units, strip) lives in [profile.release]
  # in Cargo.toml, along with the reason panic = "abort" must stay out of it. It used to
  # be set here as CARGO_PROFILE_RELEASE_* environment variables, which silently override
  # the manifest — so a cargo build outside Nix produced a different binary, and nothing
  # would have flagged the two definitions drifting apart.

  # Force strip all symbols to minimise binary size
  stripAllList = ["bin"];

  meta = {
    description = "ROM packager: Internet Archive + ScreenScraper → PKGBUILD + EmulationStation XML";
    homepage = "https://github.com/gfriloux/rompom";
    license = lib.licenses.mit;
    maintainers = [];
    mainProgram = "rompom";
  };
}
