from pathlib import Path
import csv
import re
import statistics

src = Path('/home/ubuntu/revisao_compressores/compressores.txt')
out_csv = Path('/home/ubuntu/revisao_compressores/metricas_capitulos.csv')
out_md = Path('/home/ubuntu/revisao_compressores/resumo_metricas.md')

text = src.read_text(encoding='utf-8', errors='replace')
lines = text.splitlines()

# Os títulos reais aparecem no corpo como "Capítulo N"; referências cruzadas no meio
# das frases são excluídas exigindo início de linha.
starts = []
for i, line in enumerate(lines):
    m = re.match(r'^Capítulo\s+(\d+)\s+(.+)$', line.strip())
    if m:
        n = int(m.group(1))
        if 1 <= n <= 27 and (not starts or starts[-1][0] != n):
            title_parts = [m.group(2).strip()]
            j = i + 1
            # Títulos quebrados no PDF costumam continuar numa linha indentada e sem pontuação final.
            while j < len(lines) and j <= i + 2:
                nxt = lines[j].strip()
                if not nxt:
                    break
                if re.match(r'^\d+(?:\.\d+)?\s', nxt) or nxt.startswith('Este capítulo') or nxt.startswith('O ') or nxt.startswith('Nesta '):
                    break
                if len(nxt.split()) <= 8:
                    title_parts.append(nxt)
                break
            title = ' '.join(title_parts).replace('Nor- mativa', 'Normativa')
            starts.append((n, i, title))

if len(starts) != 27:
    raise RuntimeError(f'Esperados 27 capítulos, encontrados {len(starts)}: {starts}')

ref_idx = next(i for i, line in enumerate(lines) if line.strip() == 'Referências' and i > 4000)
records = []
all_citations = set()

for pos, (n, start_i, title) in enumerate(starts):
    end_i = starts[pos + 1][1] if pos + 1 < len(starts) else ref_idx
    chunk = '\n'.join(lines[start_i:end_i])
    clean = re.sub(r'\x0c[^\n]*', ' ', chunk)
    words = re.findall(r"\b[\wÀ-ÿ]+(?:[-'][\wÀ-ÿ]+)?\b", clean, flags=re.UNICODE)
    sentences = [s.strip() for s in re.split(r'[.!?]+(?:\s+|$)', clean) if len(s.strip().split()) >= 3]
    sent_lengths = [len(re.findall(r"\b[\wÀ-ÿ]+\b", s)) for s in sentences]
    citations = sorted({int(x) for x in re.findall(r'\[(\d{1,2})\]', clean) if 1 <= int(x) <= 52})
    all_citations.update(citations)
    subsections = len(re.findall(rf'(?m)^{n}\.\d+\s+', clean))
    figures = len(re.findall(rf'Figura\s+{n}\.', clean))
    tables = len(re.findall(rf'Tabela\s+{n}\.', clean))
    eq_labels = sorted(set(re.findall(rf'\({n}\.\d+\)', clean)))
    directives = len(re.findall(r'Diretriz Técnica Final', clean, flags=re.I))
    english_terms = len(re.findall(r'\b(?:Digital Twin|oil-free|aftercooler|intercooler|header|timing|gearbox|offloading|fouling|blow-?down|workflow|edge computing|model drift|what-if|health index)\b', clean, flags=re.I))
    records.append({
        'capitulo': n,
        'titulo': title,
        'linha_inicio': start_i + 1,
        'linha_fim': end_i,
        'palavras': len(words),
        'subsecoes': subsections,
        'figuras': figures,
        'tabelas': tables,
        'equacoes_rotuladas': len(eq_labels),
        'citacoes_distintas': len(citations),
        'referencias_citadas': ', '.join(map(str, citations)),
        'frase_media_palavras': round(statistics.mean(sent_lengths), 1) if sent_lengths else 0,
        'diretrizes_finais': directives,
        'anglicismos_aprox': english_terms,
    })

with out_csv.open('w', newline='', encoding='utf-8') as f:
    writer = csv.DictWriter(f, fieldnames=records[0].keys())
    writer.writeheader()
    writer.writerows(records)

uncited = sorted(set(range(1, 53)) - all_citations)
rows = []
rows.append('# Resumo quantitativo do documento\n')
rows.append(f'Foram identificados **{len(records)} capítulos**, totalizando **{sum(r["palavras"] for r in records):,} palavras no corpo principal**.\n')
rows.append('| Cap. | Palavras | Subseções | Figuras | Tabelas | Equações | Citações | Frase média |')
rows.append('|---:|---:|---:|---:|---:|---:|---:|---:|')
for r in records:
    rows.append(f'| {r["capitulo"]} | {r["palavras"]} | {r["subsecoes"]} | {r["figuras"]} | {r["tabelas"]} | {r["equacoes_rotuladas"]} | {r["citacoes_distintas"]} | {r["frase_media_palavras"]} |')
rows.append('')
rows.append(f'Referências bibliográficas citadas ao menos uma vez no corpo: **{len(all_citations)}/52**.')
rows.append(f'Referências sem citação detectada no corpo: **{", ".join(map(str, uncited)) if uncited else "nenhuma"}**.')
rows.append('')
rows.append('Observação: as métricas são aproximadas porque a extração de texto do PDF altera algumas ligaduras, símbolos matemáticos e quebras de linha.')
out_md.write_text('\n'.join(rows) + '\n', encoding='utf-8')

print(f'Capítulos: {len(records)}')
print(f'Palavras: {sum(r["palavras"] for r in records)}')
print(f'Referências citadas: {len(all_citations)}/52')
print(f'Sem citação detectada: {uncited}')
print(out_csv)
print(out_md)
