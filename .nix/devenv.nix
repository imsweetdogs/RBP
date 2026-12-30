{ pkgs, lib, config, inputs, ... }:

{
  # Отключаем заблокированный cachix, чтобы не вис на таймаутах
  cachix.enable = false;

  # Системные либы для сборки Rust-крейтов
  packages = with pkgs; [
    pkg-config
    openssl
  ];

  # Backend: Rust
  languages.rust = {
    enable = true;
  };

  # Frontend: Nuxt + Bun
  languages.javascript = {
    enable = true;
    bun.enable = true;
  };

  enterShell = ''
    echo "🦀 Rust: $(rustc --version)"
    echo "🥟 Bun: $(bun --version)"
  '';
}
