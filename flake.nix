{
  description = "Sutom browser game";
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";

  outputs = { nixpkgs, ... }:
    let
      pkgs = nixpkgs.legacyPackages.x86_64-linux;
      browser = pkgs.playwright-driver.components.chromium-headless-shell;
    in {
      devShells.x86_64-linux.default = pkgs.mkShell {
        packages = with pkgs; [
          cargo rustc clippy rustfmt lld wasm-bindgen-cli
        ];
        CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_LINKER = "wasm-ld";
        CHROME = "${browser}/chrome-headless-shell-linux64/chrome-headless-shell";
      };
    };
}
