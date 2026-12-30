#!/usr/bin/env bash
# Compila e instala o AppleII-Rust no Linux, só para o seu usuário (não precisa de root),
# com ícone no menu e na área de trabalho. Rode de novo para atualizar.
# Builds and installs AppleII-Rust for the current user, with menu and desktop icons.
set -euo pipefail

uso() {
  cat <<'FIM'
Uso: ./instalar.sh [opção]

  (sem opção)        compila o código desta pasta e instala
  --atualizar        antes de compilar, traz a última versão do código (git pull)
  --pacote ARQUIVO   instala um pacote apple2-rust-*-linux-x64.tar.gz já pronto, sem compilar
  --sem-icone        não põe o ícone na área de trabalho (só no menu)
  --remover          desinstala; configuração, estados e impressões ficam
  --ajuda            mostra este texto

PREFIX muda o destino (padrão: ~/.local).
FIM
}

aqui=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
id=io.github.chicofigueiredo.appleii-rust
prefixo=${PREFIX:-$HOME/.local}
atualizar=0 pacote='' icone=1 remover=0

erro() { echo "instalar.sh: $*" >&2; exit 1; }

while [ $# -gt 0 ]; do
  case $1 in
    --atualizar) atualizar=1 ;;
    --pacote) [ $# -ge 2 ] || erro "--pacote precisa de um arquivo"; pacote=$2; shift ;;
    --sem-icone) icone=0 ;;
    --remover) remover=1 ;;
    -h|--help|--ajuda) uso; exit 0 ;;
    *) uso >&2; exit 2 ;;
  esac
  shift
done

[ "$(id -u)" -ne 0 ] || [ -n "${PREFIX:-}" ] || erro "rode sem sudo: a instalação é só do seu usuário"
case $prefixo in /*) ;; *) erro "PREFIX precisa ser um caminho completo" ;; esac

mesa=$(xdg-user-dir DESKTOP 2>/dev/null || true)
[ -n "$mesa" ] || mesa=$HOME/Desktop
# Sem pasta de área de trabalho configurada, o xdg-user-dir responde a própria pasta pessoal.
[ "${mesa%/}" != "${HOME%/}" ] || mesa=''
atalho=$mesa/$id.desktop
menu=$prefixo/share/applications/$id.desktop

caches() {
  if command -v update-desktop-database >/dev/null; then update-desktop-database -q "$prefixo/share/applications" || true; fi
  if command -v update-mime-database >/dev/null; then update-mime-database "$prefixo/share/mime" >/dev/null 2>&1 || true; fi
  if command -v gtk-update-icon-cache >/dev/null; then gtk-update-icon-cache -qt "$prefixo/share/icons/hicolor" 2>/dev/null || true; fi
}

if [ "$remover" = 1 ]; then
  rm -f "$prefixo/bin/apple2-rust" "$menu" "$prefixo/share/mime/packages/$id.xml"
  if [ -n "$mesa" ]; then rm -f "$atalho"; fi
  for t in 16 24 32 48 64 128 256 512; do
    rm -f "$prefixo/share/icons/hicolor/${t}x$t/apps/$id.png" "$prefixo/share/icons/hicolor/${t}x$t/apps/$id-disk.png"
  done
  caches
  echo "AppleII-Rust removido. Ficaram os discos em $prefixo/share/apple2-rust/disks,"
  echo "a configuração (~/.config/apple2-rust) e os seus dados (~/.local/share/apple2-rust)."
  exit 0
fi

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

if [ -n "$pacote" ]; then
  [ -f "$pacote" ] || erro "não achei o pacote: $pacote"
  tar -C "$tmp" -xzf "$pacote" 2>/dev/null || erro "$pacote não é um pacote .tar.gz válido"
  raiz=$(find "$tmp" -mindepth 2 -maxdepth 2 -type f -name apple2-rust -printf '%h\n' -quit)
  [ -n "$raiz" ] && [ -f "$raiz/install.sh" ] || erro "$pacote não é um pacote do AppleII-Rust para Linux"
else
  cd "$aqui"
  [ -f packaging/package.sh ] || erro "rode este script na pasta do código do AppleII-Rust, ou use --pacote"
  command -v cargo >/dev/null || erro "falta o Rust. Instale em https://rustup.rs e rode de novo"
  if command -v pkg-config >/dev/null; then
    falta=''
    for b in alsa libudev xkbcommon wayland-client; do pkg-config --exists "$b" || falta="$falta $b"; done
    [ -z "$falta" ] || erro "faltam bibliotecas:$falta
No Debian e no Ubuntu:
  sudo apt-get install pkg-config libasound2-dev libudev-dev libxkbcommon-dev libwayland-dev"
  else
    erro "falta o pkg-config (Debian e Ubuntu: sudo apt-get install pkg-config)"
  fi
  if [ "$atualizar" = 1 ]; then git pull --ff-only; fi
  echo "Compilando. Na primeira vez leva alguns minutos..."
  cargo build --release --locked -p apple2-rust
  versao=$(sed -n '/^\[workspace\.package\]/,/^\[/{s/^version *= *"\(.*\)".*/\1/p}' Cargo.toml | head -n1)
  # O mesmo empacotador das releases, num diretório temporário: dist/ não é tocado.
  TMPDIR="$tmp" DIST="$tmp" packaging/package.sh linux "$versao" "${CARGO_TARGET_DIR:-target}/release" >/dev/null
  tar -C "$tmp" -xzf "$tmp/apple2-rust-$versao-linux-x64.tar.gz"
  raiz=$tmp/apple2-rust-$versao-linux-x64
fi

PREFIX=$prefixo sh "$raiz/install.sh" >/dev/null

# Caminho completo no atalho: ~/.local/bin nem sempre está no PATH da sessão gráfica.
sed -i "s|^Exec=.*|Exec=\"$prefixo/bin/apple2-rust\" %f|" "$menu"
caches

if [ "$icone" = 1 ] && [ -n "$mesa" ]; then
  mkdir -p "$mesa"
  install -m755 "$menu" "$atalho"
  # O GNOME só abre atalhos marcados como confiáveis.
  if command -v gio >/dev/null; then gio set "$atalho" metadata::trusted true 2>/dev/null || true; fi
fi

echo "Pronto: AppleII-Rust instalado em $prefixo/bin/apple2-rust"
echo "Abra pelo menu de aplicativos (Jogos ou Emuladores)$([ "$icone" = 1 ] && [ -n "$mesa" ] && echo ' ou pelo ícone na área de trabalho')."
case ":$PATH:" in
  *":$prefixo/bin:"*) ;;
  *) echo "Para chamar apple2-rust no terminal, ponha $prefixo/bin no PATH." ;;
esac
