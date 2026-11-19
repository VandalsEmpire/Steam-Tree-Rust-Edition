#!/usr/bin/env python3
"""Confere apenas os totais de COMPARAÇÕES DE INSERÇÃO citados no resumo.

Os valores de referência foram informados na revisão do resumo.
Os tempos, buscas e remoções não são validados aqui.
"""
import csv
import sys
from pathlib import Path

ESPERADOS = {
    ("arquivo", "BST"): 2_528_806,
    ("arquivo", "AA-TREE"): 2_037_246,
    ("arquivo", "AVL"): 1_990_693,
    ("ordenado", "BST"): 199_990_000,
    ("ordenado", "AA-TREE"): 366_469,
    ("ordenado", "AVL"): 267_233,
}

caminho = Path(sys.argv[1] if len(sys.argv) > 1 else "data/metricas.csv")
if not caminho.is_file():
    sys.exit(f"Arquivo não encontrado: {caminho}. Gere-o com 'cargo run --release --bin metricas'.")

vistos = {}
with caminho.open(newline="", encoding="utf-8-sig") as arq:
    leitor = csv.DictReader(arq)
    faltantes = {"cenario", "arvore", "operacao", "operacoes", "comparacoes"} - set(leitor.fieldnames or [])
    if faltantes:
        sys.exit("Colunas ausentes: " + ", ".join(sorted(faltantes)))
    for linha in leitor:
        if linha["operacao"].strip().lower() != "inserir":
            continue
        chave = (linha["cenario"].strip().lower(), linha["arvore"].strip().upper())
        if chave in ESPERADOS:
            vistos[chave] = (int(linha["comparacoes"]), int(linha["operacoes"]))

erros = 0
for (cenario, arvore), esperado in ESPERADOS.items():
    obtido = vistos.get((cenario, arvore))
    if obtido is None:
        print(f"FALTA: {cenario}/{arvore} - inserção")
        erros += 1
    elif obtido[0] != esperado:
        print(f"DIVERGÊNCIA: {cenario}/{arvore}: CSV {obtido[0]:,}; parecer {esperado:,}")
        erros += 1
    else:
        print(f"OK: {cenario:8} {arvore:3} = {obtido[0]:>11,} comparações / {obtido[1]:>6,} inserções = {obtido[0]/obtido[1]:.2f} comp./ins.")

if erros:
    sys.exit(f"\n{erros} divergência(s). Confira os dados e atualize o resumo se necessário.")
print("\nConferidos os seis totais de comparações de inserção do parecer.")
