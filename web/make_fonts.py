#!/usr/bin/env python3
"""Small fonts for the other languages: Baloo 2 for Latin letters + only the signs the game uses.
Run again after changing assets/words/*.txt.
  python3 web/make_fonts.py FOLDER   (FOLDER holds the unpacked npm packages @fontsource/{zcool-kuaile,m-plus-rounded-1c,jua,nunito})"""
import sys, pathlib, glob
from fontTools.ttLib import TTFont
from fontTools.ttLib.scaleUpem import scale_upem
from fontTools.merge import Merger
from fontTools import subset
R = pathlib.Path(__file__).parent.parent / 'assets'
src = sys.argv[1]
def cut(path, chars, out):
    f = TTFont(path); f.flavor = None
    if f['head'].unitsPerEm != 1000: scale_upem(f, 1000)
    o = subset.Options(); o.layout_features = []; o.hinting = False; o.drop_tables += ['GSUB', 'GPOS', 'GDEF', 'gasp', 'prep', 'vhea', 'vmtx', 'STAT', 'DSIG', 'VORG']
    s = subset.Subsetter(o); s.populate(unicodes=[ord(c) for c in chars]); s.subset(f); f.save(out)
base = set(TTFont(R / 'Baloo2.ttf').getBestCmap())
for name, langs, own, pats in [
    ('zh', ['zh'], '简体中文', ['zcool-kuaile-chinese-simplified-400-normal.woff2']),
    ('ja', ['ja'], '日本語', ['m-plus-rounded-1c-japanese-800-normal.woff2']),
    ('ko', ['ko'], '한국어', ['jua-korean-400-normal.woff2']),
    ('cy', ['ru', 'bg'], 'РусскийБългарски', ['nunito-cyrillic-800-normal.woff2']),
]:
    # every sign that is used (also in the texts of the App Store version), except those Baloo 2 has
    t = set(own + ''.join(l.split('\t')[1] for g in langs for l in (R / f'words/{g}.txt').read_text().splitlines()))
    ios = R.parent / 'ios/prepare.py'
    if ios.exists():
        i = ['zh', 'ja', 'ko', 'cy'].index(name)
        t |= {c for c in ios.read_text('utf-8') if [0x4e00 <= ord(c) < 0xa000 or 0x3000 <= ord(c) < 0x3040 or ord(c) > 0xff00, 0x3000 <= ord(c) < 0xa000 or ord(c) > 0xff00, 0xac00 <= ord(c) < 0xd7a4, 0x400 <= ord(c) < 0x500][i]}
    need = {c for c in t if ord(c) not in base and c != '\n'}
    keep = [chr(c) for c in base if c < 0x250 or 0x2000 <= c < 0x2100 or 0x1e00 <= c < 0x1f00]
    cut(R / 'Baloo2.ttf', keep, '/tmp/a.ttf')
    path = glob.glob(f'{src}/**/{pats[0]}', recursive=True)[0]
    have = set(TTFont(path).getBestCmap())
    miss = [c for c in need if ord(c) not in have]
    if miss: print('  NOT IN FONT', name, ''.join(sorted(miss)))
    cut(path, [c for c in need if ord(c) in have], '/tmp/b.ttf')
    m = Merger().merge(['/tmp/a.ttf', '/tmp/b.ttf'])
    m.save(R / f'words/{name}.ttf')
    print(name, len(need), 'signs', (R / f'words/{name}.ttf').stat().st_size)
