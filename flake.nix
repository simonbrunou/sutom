{
  description = "Sutom browser game";
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";

  # Use the same release as Docker while nixpkgs ships 0.2.130.
  inputs.bindgen = {
    url = "https://github.com/wasm-bindgen/wasm-bindgen/releases/download/0.2.131/wasm-bindgen-0.2.131-x86_64-unknown-linux-musl.tar.gz";
    flake = false;
  };

  outputs = { nixpkgs, bindgen, ... }:
    let
      pkgs = nixpkgs.legacyPackages.x86_64-linux;
      bindgenCli = pkgs.runCommand "wasm-bindgen-cli" {} ''
        install -Dm755 -t "$out/bin" ${bindgen}/{wasm-bindgen,wasm-bindgen-test-runner,wasm2es6js}
      '';
      browser = pkgs.playwright-driver.components.chromium-headless-shell;
    in {
      devShells.x86_64-linux.default = pkgs.mkShell {
        packages = with pkgs; [
          cargo rustc clippy rustfmt lld bindgenCli
        ];
        CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_LINKER = "wasm-ld";
        CHROME = "${browser}/chrome-headless-shell-linux64/chrome-headless-shell";
      };
    };
}
