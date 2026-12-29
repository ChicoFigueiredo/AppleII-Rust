#!/usr/bin/env bash
# Aceite de impressão com software CP/M na Z80 SoftCard, com os discos do dono (nunca no Git).
#
# Uso: tools/aceite-cpm.sh [-j N] [roteiro.txt ...]
#   sem argumentos: todos os tests/cpm/*.txt; um roteiro por vez por padrão (-j N roda N ao mesmo tempo,
#   com N até 4). Cada roteiro é um emulador inteiro: rode-os em fila, não em paralelo sem necessidade.
#
# Cada roteiro é um arquivo do printshop_drive (um comando por linha; `#` começa comentário)
# com estas diretivas de cabeçalho, lidas por este script:
#   #disco A <arquivo>        disco do cache, copiado para a pasta temporária como A.dsk
#   #disco C <arquivo>        segundo disco do cache (trocado no meio do roteiro com `insert`)
#   #disco D <arquivo>        terceiro disco do cache (idem)
#   #espera-tela <texto>      o texto tem de aparecer na saída de `text` (ou seja, na tela)
#   #espera-impressao <texto> o texto tem de estar nos bytes que a impressora recebeu
#   #trabalhos <n>            número exato de Trabalhos de impressão fechados
# Nos comandos, @A@, @B@, @C@ e @D@ viram os caminhos das cópias; @B@ é sempre um disco vazio
# (143360 bytes 0xE5) criado na hora.
#
# Resultado por roteiro: PASS, FAIL (com o motivo) ou BLOCKED (disco do cache ausente).
# Código de saída: 0 = tudo PASS; 1 = algum FAIL; 2 = algum BLOCKED e nenhum FAIL.
#
# Variáveis: CPM_CACHE (padrão target/conformance-cache/cpu-cards/cpm),
#            PRINTSHOP_DRIVE (padrão target/release/examples/printshop_drive).
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
CACHE="${CPM_CACHE:-$ROOT/target/conformance-cache/cpu-cards/cpm}"
DRIVE="${PRINTSHOP_DRIVE:-$ROOT/target/release/examples/printshop_drive}"
JOBS=1
TMP="$(mktemp -d "${TMPDIR:-/tmp}/aceite-cpm.XXXXXX")"
trap 'rm -rf "$TMP"' EXIT

# Roda um roteiro e imprime uma linha: PASS|FAIL|BLOCKED nome: detalhe
um() {
    local rot="$1" nome dir falhas="" conf=0 letra arq t n rc
    nome="$(basename "$rot" .txt)"
    dir="$TMP/run-$nome"
    mkdir -p "$dir/out"
    local -A fontes=()
    local telas=() impressoes=() trabalhos=""
    while IFS= read -r l; do
        case "$l" in
            '#disco '*) l="${l#'#disco '}"; letra="${l%% *}"; fontes[$letra]="${l#* }" ;;
            '#espera-tela '*) telas+=("${l#'#espera-tela '}") ;;
            '#espera-impressao '*) impressoes+=("${l#'#espera-impressao '}") ;;
            '#trabalhos '*) trabalhos="${l#'#trabalhos '}" ;;
        esac
    done < "$rot"

    # Discos: a ausência de qualquer disco do cache deixa o roteiro BLOCKED.
    for letra in "${!fontes[@]}"; do
        if [ ! -f "$CACHE/${fontes[$letra]}" ]; then
            echo "BLOCKED $nome: disco ausente em $CACHE/${fontes[$letra]}"
            return
        fi
        cp "$CACHE/${fontes[$letra]}" "$dir/$letra.dsk" || { echo "FAIL $nome: cópia do disco $letra"; return; }
    done
    tr '\0' '\345' < /dev/zero | head -c 143360 > "$dir/B.dsk"
    local sed_args=(-e "s|@B@|$dir/B.dsk|g")
    for letra in "${!fontes[@]}"; do sed_args+=(-e "s|@$letra@|$dir/$letra.dsk|g"); done
    sed "${sed_args[@]}" "$rot" > "$dir/roteiro.txt"

    "$DRIVE" "$dir/roteiro.txt" "$dir/out" > "$dir/stdout" 2> "$dir/stderr"
    rc=$?
    if [ "$rc" -ne 0 ]; then
        falhas="driver saiu com $rc: $(tail -n 1 "$dir/stderr")"
    elif grep -q '^TIMEOUT' "$dir/stdout"; then
        falhas="espera esgotada: $(grep -m 1 '^TIMEOUT' "$dir/stdout")"
    else
        for t in "${telas[@]}"; do
            conf=$((conf + 1))
            grep -qF -- "$t" "$dir/stdout" || falhas+="; tela sem \"$t\""
        done
        for t in "${impressoes[@]}"; do
            conf=$((conf + 1))
            grep -aqF -- "$t" "$dir/out/raw.bin" || falhas+="; impressão sem \"$t\""
        done
        if [ -n "$trabalhos" ]; then
            conf=$((conf + 1))
            n="$(grep -c '^job closed' "$dir/stdout")"
            [ "$n" = "$trabalhos" ] || falhas+="; $n Trabalho(s) de impressão, esperado $trabalhos"
        fi
    fi
    if [ -n "$falhas" ]; then
        echo "FAIL $nome: ${falhas#; }"
    else
        echo "PASS $nome: $conf conferências, $(wc -c < "$dir/out/raw.bin") bytes impressos"
    fi
}

if [ ! -x "$DRIVE" ]; then
    echo "ERRO: $DRIVE não existe; rode: cargo build --release -p apple2-rust --example printshop_drive" >&2
    exit 1
fi

if [ "${1:-}" = "-j" ]; then
    JOBS="${2:?uso: -j N}"
    case "$JOBS" in [1-4]) ;; *) echo "ERRO: -j aceita de 1 a 4" >&2; exit 1 ;; esac
    shift 2
fi

if [ "$#" -gt 0 ]; then
    roteiros=("$@")
else
    roteiros=("$ROOT"/tests/cpm/*.txt)
fi

mkdir -p "$TMP/res"
for r in "${roteiros[@]}"; do
    while [ "$(jobs -rp | wc -l)" -ge "$JOBS" ]; do wait -n; done
    um "$r" > "$TMP/res/$(basename "$r" .txt).res" &
done
wait

cat "$TMP"/res/*.res
pass=$(cat "$TMP"/res/*.res | grep -c '^PASS ')
fail=$(cat "$TMP"/res/*.res | grep -c '^FAIL ')
blocked=$(cat "$TMP"/res/*.res | grep -c '^BLOCKED ')
echo "total: $pass PASS, $fail FAIL, $blocked BLOCKED"
[ "$fail" -gt 0 ] && exit 1
[ "$blocked" -gt 0 ] && exit 2
exit 0
