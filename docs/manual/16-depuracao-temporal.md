# Depuração temporal (rewind)

O depurador (F7) volta no tempo: desfaz uma instrução, volta N instruções ou reexecuta adiante com as mesmas teclas. **É uma extensão do AppleII-Rust; o AppleWin não tem isso, e por isso os comandos `REWIND`, `STEPBACK` e `REPLAY` têm nomes nossos.**

## Como funciona

A gravação começa quando você abre o depurador e é descartada quando você sai dele e a Máquina volta a rodar solta; fora do depurador não há custo nenhum. Se você sair com breakpoints ativos, o depurador continua conduzindo a Máquina e a gravação continua. São guardadas duas coisas:

- **Checkpoints incrementais.** Um a cada `T`, `P` ou Space, e pelo menos um a cada 50.000 instruções durante o `G`. A cada 16 checkpoints há um com o estado completo; os outros guardam só as páginas de 256 bytes da RAM que mudaram, mais o resto do estado (que é pequeno).
- **Um log de entradas:** teclas, colagem de texto, botões, paddles, reset e o fim de cada lote de execução, cada uma com a contagem de instruções em que aconteceu.

Voltar para a instrução `t` restaura o checkpoint mais recente até `t` e reexecuta até lá, reaplicando as entradas do log. Como o núcleo é determinístico (ADR 0001), o estado fica idêntico ao original, inclusive nas cartas com CPU própria.

## Comandos do depurador

Os números são hexadecimais, como em todo o depurador.

| Comando | Efeito |
| --- | --- |
| `REWIND [n]` | volta `n` instruções (1 se omitido) |
| `STEPBACK [n]` | o mesmo, como passo reverso |
| `REPLAY` | reexecuta adiante, com as entradas do log, até o ponto mais novo |
| `HELP REWIND` | ajuda de cada um |

Um exemplo, para achar quem escreveu errado na tela:

```
BPMW 400        para quando alguém escrever em $400
G
STEPBACK 10     volta 16 instruções antes da escrita
T               e anda para a frente de novo, olhando
REPLAY          volta ao ponto onde o breakpoint parou
```

Os comandos não funcionam dentro de scripts (`RUN`). Depois de voltar, se a instrução sob o cursor acerta um breakpoint, o primeiro `G` ou `T` para nela de novo; o seguinte executa.

O que altera a Máquina por fora da execução (por exemplo `300:EA`, `R`, `OUT`, o mouse numa carta de mouse) abre uma "lacuna": o estado de antes continua alcançável, mas a reexecução não atravessa a lacuna. Trocar de disquete ou de disco rígido, religar a Máquina, carregar um estado, rodar um script que escreve e executa, ou uma carta Breakpoint interceptando os breakpoints recomeçam a gravação do zero.

Se você voltar e então der uma entrada nova (uma tecla) ou executar uma instrução, o futuro antigo é descartado e um novo começa.

## Limites

A gravação usa no máximo 64 MB (e 1024 checkpoints). Ao passar disso, o checkpoint **mais antigo** é descartado, e com ele o trecho do log que ficou para trás. Com muita RAM (RamWorks III de 8 MB) cabem menos pontos, e o alcance diminui. Pedir mais do que há responde `Out of range`, com o intervalo gravado, e não muda nada.

## Recursos externos: parados durante o replay

Durante a reexecução, a impressora não imprime de novo, a porta serial do SSC não envia nem recebe e o Uthernet não toca na rede. O relógio do ThunderClock continua sendo o do computador. Na prática:

- o estado interno dessas cartas é restaurado como o de qualquer outra;
- o que chegou de fora pela serial ou pela rede não é gravado, então um programa que leu esses dados pode reexecutar de outro jeito;
- conexões TCP e UDP do Uthernet II não sobrevivem à volta;
- se depois de voltar você executar de novo para a frente (e não com `REPLAY`), é execução nova: a impressora imprime outra vez.

## Limitações

- **O conteúdo das imagens de disco não volta no tempo.** O que o programa gravou no disquete ou no disco rígido continua no arquivo; reexecutar repete as mesmas gravações. Para depurar um programa que grava, use uma cópia da imagem.
