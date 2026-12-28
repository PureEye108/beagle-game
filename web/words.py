#!/usr/bin/env python3
"""Lists every English text of The Beagle Game (needed for assets/beagle_words.txt)."""
import re, pathlib
R = pathlib.Path(__file__).parent.parent
S = r'"((?:[^"\\]|\\.)*)"'
seen = []
for f in ['src/bin/BeagleGame.rs', 'src/beagle_together.rs', 'src/kit.rs', 'src/bg/choir.rs']:
    t = (R / f).read_text()
    pat = [r'\.tr\(\s*' + S + r',\s*' + S] + ([] if 'kit' in f else [r'\(' + S + r',\s*' + S + r'[,)]'])
    for m in sorted((m for p in pat for m in re.finditer(p, t)), key=lambda m: m.start()):
        e = m[1].replace('\\"', '"')
        if e not in seen and not re.fullmatch(r'h\d+|[\d.]+|', e):
            seen.append(e)
if __name__ == '__main__':
    print(len(seen))
    for i, e in enumerate(seen): print(f'{i}|{e}')
