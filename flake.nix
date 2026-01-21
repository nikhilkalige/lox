{
  inputs = {
    fenix = {
      url = "github:nix-community/fenix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs =
    {
      self,
      nixpkgs,
      fenix,
      flake-utils,
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        name = "lox";

        pkgs = import nixpkgs { inherit system; };

        fenixPkgs = fenix.packages.${system};
        rustChannel = fenixPkgs.complete;
        rustToolchain = rustChannel.withComponents [
          "cargo"
          "rustc"
          "rust-src"
          "rust-std"
          "rustfmt"
          "clippy"
        ];
      in
      rec {
        # nix develop
        devShell = pkgs.mkShell {
          PKG_CONFIG_PATH = "${pkgs.openssl.dev}/lib/pkgconfig";

          nativeBuildInputs = with pkgs; [
            rustToolchain
          ];
        };
      }
    );
}
