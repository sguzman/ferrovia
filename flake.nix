{
  description = "Ferrovia Rust benchmark development environment";
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-25.11";
  outputs = { self, nixpkgs }: let
    systems = [ "x86_64-linux" "aarch64-linux" ];
    forAll = nixpkgs.lib.genAttrs systems;
  in {
    devShells = forAll (system: let pkgs = import nixpkgs { inherit system; }; in {
      # Native release binaries deliberately use the host's existing C linker.
      # All QA support tools are provided by this pinned shell.
      qa = pkgs.mkShellNoCC {
        packages = with pkgs; [
          rustup time sccache curl cacert git bash coreutils findutils
          gnugrep gnused gawk gnutar gzip
        ];
        shellHook = ''
          export FERROVIA_QA_NIX=1
          export FERROVIA_TIME="${pkgs.time}/bin/time"
        '';
      };
      default = pkgs.mkShell {
        packages = with pkgs; [ cargo rustc rustfmt clippy git time binutils sccache mold ];
      };
    });
  };
}
