"""C107: the corrected run (supervisor ruling 53) differs from the first one only in C_A of set A and C_N of set F."""
import json
import os

FOLDER = os.path.join(os.path.dirname(os.path.abspath(__file__)), '../data/reference/c107')
ALLOWED = {('A', 'CA'), ('F', 'CN')}


def read(name):
    with open(os.path.join(FOLDER, name)) as f:
        return json.load(f)


def leaves(value, path=()):
    if isinstance(value, dict):
        for k, v in value.items():
            yield from leaves(v, (*path, k))
    elif isinstance(value, list):
        for i, v in enumerate(value):
            yield from leaves(v, (*path, i))
    else:
        yield path, value


def allowed(path, first):
    if path[0] == 'points':
        row = first['points'][path[1]]
        return (row['set'], row['item']) in ALLOWED
    group = path[2] if path[0] == 'listed only' and len(path) > 2 else path[1] if len(path) > 1 else ''
    words = str(group).split()
    return bool(words) and (words[0], words[-1]) in ALLOWED


first, second = read('comparison.json'), read('comparison_corrected.json')
a, b = dict(leaves(first)), dict(leaves(second))
changed = {p for p in a.keys() | b.keys() if a.get(p) != b.get(p)}
wrong = sorted((p for p in changed if not allowed(p, first)), key=str)
assert not wrong, wrong[:10]
print(f'{len(a)} numbers and labels, {len(changed)} changed, all in C_A of A and C_N of F')
for name, s in first['by set'].items():
    if s != second['by set'][name]:
        print(name, '\n  first    ', s, '\n  corrected', second['by set'][name])
