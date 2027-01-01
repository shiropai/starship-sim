"""Shares of a batch of C136 flights that GitHub Actions flew (ruling 122, section 4): sealing, joining, comparing.

    python3 tools/c136_shards.py seal RAW.jsonl SEALED.jsonl COMMIT     one share, with its number of lines and SHA-256 at the end
    python3 tools/c136_shards.py join DIRECTORY OUT.jsonl COMMIT        every share of a batch, or nothing
    python3 tools/c136_shards.py gather DIRECTORY LIST.json UNFINISHED.json OUT.jsonl COMMIT    a batch of which some flights were flown in shares of another size (ruling 153, section 5 (5)), or nothing
    python3 tools/c136_shards.py both BATCH1.jsonl BATCH2.jsonl OUT.jsonl    the two joined batches that are judged, for c136_closed_verdicts.py
    python3 tools/c136_shards.py same A.jsonl B.jsonl                   raw files or joined ones: the same flights bit for bit, but for the seconds
    python3 tools/c136_shards.py --check                                made-up shares

NOT REVIEWED, NOT VALIDATED. A share that is missing, cut off or made by another program or table stops the join.
"""
import hashlib
import json
import sys
import tempfile
from pathlib import Path

LABEL = 'not reviewed, not validated'
BATCHES = {1: 328, 2: 2436, 3: 4800, 4: 360, 5: 1160, 6: 1589}     # 4: the causes of what batch 1 missed; 5 and 6: the new ones (rulings 127, 129 and 146); held against the lists by tests/lint/c136_batches.test.ts
JUDGED = (1, 2)
ORDER = ('development: main', 'development: half step', 'development: everything known')
OWN = ('share', 'flights')      # of the header, different in every share


class Refused(Exception):
    pass


def need(good, why):
    if not good:
        raise Refused(why)


def key(line):
    row = json.loads(line)
    return row['set'], row['number']


def seal(raw, target, commit):
    text = Path(raw).read_text()
    need(text.endswith('\n'), 'the last line is cut off')
    lines = text.splitlines()
    head = json.loads(lines[0])
    need(head['commit'] == commit, f'made by {head["commit"]}')
    need(len(lines) - 1 == head['flights'] == len({key(x) for x in lines[1:]}), f'{len(lines) - 1} flights, not {head["flights"]}')
    end = json.dumps({'end': len(lines) - 1, 'sha256': hashlib.sha256(text.encode()).hexdigest()})
    with open(target, 'x') as f:
        f.write(text + end + '\n')


def opened(path):
    """Header and flights of a sealed share."""
    text = Path(path).read_text()
    need(text.endswith('\n') and '\n' in text[:-1], f'{path}: cut off')
    body, end = text[:-1].rsplit('\n', 1)
    end = json.loads(end)
    need(end.get('sha256') == hashlib.sha256((body + '\n').encode()).hexdigest(), f'{path}: not the file that was sealed')
    lines = body.splitlines()
    need(len(lines) - 1 == end['end'], f'{path}: {len(lines) - 1} flights, sealed {end["end"]}')
    return json.loads(lines[0]), lines[1:]


def join(directory, target, commit, sizes=BATCHES):
    shares = [opened(p) for p in sorted(Path(directory).glob('*.jsonl'))]
    need(shares, 'no share')
    common = [{k: v for k, v in head.items() if k not in OWN} for head, _ in shares]
    need(all(c == common[0] for c in common), 'shares of different programs, tables or batches')
    head = common[0]
    need(head['commit'] == commit and head['label'] == LABEL and head['every'] == 1, f'not the whole batch of {commit}')
    need(head.get('rustc'), 'no compiler on record')
    need(sorted(h['share'] for h, _ in shares) == list(range(head['shares'])), f'not all {head["shares"]} shares')
    flights = [x for _, lines in shares for x in lines]
    need(len(flights) == len({key(x) for x in flights}) == head['flights_of_all_shares'] == sizes[head['batch']], f'{len(flights)} flights')
    write(target, head, flights)


def read_share(path):
    """Header and flights of a sealed file, or of one that the time limit ended, and which of the two it is."""
    text = Path(path).read_text()
    need(text.endswith('\n'), f'{path}: the last line is cut off')
    lines = text.splitlines()
    if 'end' in json.loads(lines[-1]):
        return (*opened(path), True)
    return json.loads(lines[0]), lines[1:], False


def own_flights(path, listed):
    """One file: its header without what differs between shares, its flights and its places
    in the list. Every flight must be one of the share that the header names."""
    head, flights, sealed = read_share(path)
    share, shares = head['share'], head['shares']
    need(0 <= share < shares, f'{path}: share {share} of {shares}')
    places = range(share, len(listed), shares)
    need(head['flights'] == len(places) and head['flights_of_all_shares'] == len(listed), f'{path}: not a share of this list')
    need(len(flights) == len(places) if sealed else len(flights) < len(places), f'{path}: {len(flights)} of {len(places)} flights')
    need({key(x) for x in flights} <= {listed[i] for i in places}, f'{path}: a flight of another share')
    return {k: v for k, v in head.items() if k not in (*OWN, 'shares')}, flights, places


def gather(directory, order, unfinished, target, commit, sizes=BATCHES):
    """Joins shares of any size. What did not finish is listed one by one, with its reason:
    it was flown alone and its file has no flight, or a review says why it is not flown again."""
    listed = [tuple(x) for x in json.loads(Path(order).read_text())]
    files = [own_flights(p, listed) for p in sorted(Path(directory).glob('*.jsonl'))]
    need(files, 'no share')
    head = files[0][0]
    need(all(h == head for h, _, _ in files), 'shares of different programs, tables, compilers or batches')
    need(head['commit'] == commit and head['label'] == LABEL and head['every'] == 1 and head.get('rustc'), f'not the whole batch of {commit}')
    need(len(listed) == len(set(listed)) == sizes[head['batch']], f'{len(listed)} flights in the list')
    flights = [x for _, lines, _ in files for x in lines]
    found = {key(x) for x in flights}
    need(len(found) == len(flights), 'a flight is there twice')
    left = json.loads(Path(unfinished).read_text())
    missing = {(x['set'], x['number']) for x in left}
    need(len(missing) == len(left) and not missing & found and missing | found == set(listed), f'{len(found)} flights and {len(left)} unfinished are not the {len(listed)} of the list')
    alone = {listed[places[0]] for _, lines, places in files if len(places) == 1 and not lines}
    for x in left:
        need(x.get('review') or (x['set'], x['number']) in alone, f'{x["set"]} {x["number"]}: neither flown alone nor ruled out by a review')
    write(target, {**head, 'flights': len(flights), 'flights_of_all_shares': len(listed), 'unfinished': left}, flights)


def write(target, head, flights):
    place = lambda x: (ORDER.index(x[0]) if x[0] in ORDER else len(ORDER), x)
    with open(target, 'x') as f:
        f.write(json.dumps(head) + '\n' + ''.join(x + '\n' for x in sorted(flights, key=lambda x: place(key(x)))))


def both(first, second, target, sizes=BATCHES):
    """Batches 1 and 2 as one file: the same program, tables and compiler, every flight once."""
    found = [Path(p).read_text().splitlines() for p in (first, second)]
    heads = [json.loads(lines[0]) for lines in found]
    need([h.get('batch') for h in heads] == list(JUDGED), 'not batch 1 and batch 2')
    common = [{k: v for k, v in h.items() if k not in ('batch', 'shares', 'flights_of_all_shares')} for h in heads]
    need(common[0] == common[1] and common[0].get('rustc') and common[0]['every'] == 1, 'batches of different programs, tables or compilers')
    flights = [x for lines in found for x in lines[1:]]
    need([len(lines) - 1 for lines in found] == [sizes[b] for b in JUDGED] and len({key(x) for x in flights}) == len(flights), 'a flight is missing or there twice')
    write(target, {**common[0], 'batches': JUDGED, 'flights': len(flights)}, flights)


def same(a, b):
    """Numbers of flights in both; refuses when one of them differs."""
    def read(path):
        rows = [json.loads(x) for x in Path(path).read_text().splitlines()]
        return {(r['set'], r['number']): json.dumps(r['rows'], sort_keys=True) for r in rows if 'set' in r}
    a, b = read(a), read(b)
    both = a.keys() & b.keys()
    other = sorted(k for k in both if a[k] != b[k])
    need(both and not other, f'{len(other)} of {len(both)} differ: {other[:5]}')
    return len(both)


def refuses(what, *args, **more):
    try:
        what(*args, **more)
    except Refused:
        return
    raise AssertionError(f'{what.__name__}{args}: not refused')


def check_gather(tmp, commit):
    """Seven flights: two shares of three, the second ended by the limit after one flight;
    what it lacks flown alone, one of them without an end; one left out by a review."""
    listed = [[ORDER[0], n] for n in range(7)]
    (tmp / 'list.json').write_text(json.dumps(listed))
    left = [{'set': ORDER[0], 'number': 4, 'why': 'not finished within the limit'}, {'set': ORDER[0], 'number': 6, 'review': 'made up'}]

    def part(folder, name, share, shares, numbers, sealed=True, **more):
        rows = [{'set': ORDER[0], 'number': n, 'seconds': 1, 'rows': {'x': n / 3}} for n in numbers]
        head = {'commit': commit, 'label': LABEL, 'batch': 6, 'share': share, 'shares': shares, 'every': 1, 'flights_of_all_shares': 7, 'flights': len(range(share, 7, shares)), 'inertia_sha256': 'x', 'rustc': 'rustc 1', **more}
        text = ''.join(json.dumps(x) + '\n' for x in [head, *rows])
        end = json.dumps({'end': len(rows), 'sha256': hashlib.sha256(text.encode()).hexdigest()}) + '\n'
        (folder / f'{name}.jsonl').write_text(text + (end if sealed else ''))

    def good(name):
        d = tmp / name
        d.mkdir()
        part(d, 'a', 1, 3, [1], sealed=False)
        part(d, 'b', 2, 3, [2, 5])
        part(d, 'c', 0, 3, [0], sealed=False)
        part(d, 'd', 3, 7, [3])
        part(d, 'e', 4, 7, [], sealed=False)
        return d

    def run(d, unfinished=left, size=7, by=commit, out='x'):
        (tmp / 'left.json').write_text(json.dumps(unfinished))
        return gather(d, tmp / 'list.json', tmp / 'left.json', tmp / out, by, {6: size})
    run(good('gather'), out='gathered')
    head, *rows = [json.loads(x) for x in (tmp / 'gathered').read_text().splitlines()]
    assert [r['number'] for r in rows] == [0, 1, 2, 3, 5] and head['unfinished'] == left and head['flights'] == 5 and 'shares' not in head
    refuses(run, good('g commit'), by='b' * 40)
    refuses(run, good('g size'), size=8)
    refuses(run, good('g one left out'), unfinished=left[:1])
    refuses(run, good('g there and unfinished'), unfinished=[*left, {'set': ORDER[0], 'number': 3, 'review': 'x'}])
    refuses(run, good('g listed twice'), unfinished=[*left, left[0]])
    refuses(run, good('g no reason'), unfinished=[left[0], {'set': ORDER[0], 'number': 6, 'why': 'not finished'}])
    for name, args in {'twice': (1, 7, [1]), 'other share': (1, 7, [6]), 'two in one': (1, 7, [1, 6]), 'share out of range': (7, 7, [])}.items():
        d = good(f'g {name}')
        part(d, 'f', *args)
        refuses(run, d)
    for name, more in {'other table': {'inertia_sha256': 'y'}, 'other compiler': {'rustc': 'rustc 2'}, 'other commit': {'commit': 'b' * 40}, 'other batch': {'batch': 5}, 'some': {'every': 2}}.items():
        d = good(f'g {name}')
        part(d, 'd', 3, 7, [3], **more)
        refuses(run, d)
    d = good('g bent')
    (d / 'b.jsonl').write_text((d / 'b.jsonl').read_text().replace('0.66', '0.67'))
    refuses(run, d)
    d = good('g cut')
    (d / 'a.jsonl').write_text((d / 'a.jsonl').read_text()[:-5])
    refuses(run, d)
    d = good('g sealed too early')
    part(d, 'a', 1, 3, [1])
    refuses(run, d)
    assert not (tmp / 'x').exists()


def check():
    commit = 'a' * 40
    with tempfile.TemporaryDirectory() as tmp:
        tmp = Path(tmp)

        def make(name, shares=3, total=7, change=lambda head, rows: None):
            (tmp / name).mkdir()
            for i in range(shares):
                rows = [{'set': ORDER[0], 'number': n, 'seconds': i, 'rows': {'x': n / 3}} for n in range(i, total, shares)]
                head = {'commit': commit, 'label': LABEL, 'batch': 1, 'share': i, 'shares': shares, 'every': 1, 'flights_of_all_shares': total, 'flights': len(rows), 'inertia_sha256': 'x', 'rustc': 'rustc 1'}
                change(head, rows)
                raw = tmp / f'{name}{i}.raw'
                raw.write_text(''.join(json.dumps(x) + '\n' for x in [head, *rows]))
                seal(raw, tmp / name / f'{i}.jsonl', commit)
            return tmp / name
        size = {1: 7}
        whole, alone = make('good'), make('alone', shares=1)
        for d in (whole, alone):
            join(d, f'{d}.joined', commit, size)
        assert same(f'{whole}.joined', f'{alone}.joined') == 7
        assert [json.loads(x)['number'] for x in Path(f'{whole}.joined').read_text().splitlines()[1:]] == list(range(7))
        refuses(join, whole, tmp / 'x', 'b' * 40, size)
        refuses(join, whole, tmp / 'x', commit, {1: 8})
        refuses(seal, tmp / 'good0.raw', tmp / 'x', 'b' * 40)
        (tmp / 'cut.raw').write_text((tmp / 'good0.raw').read_text()[:-5])
        refuses(seal, tmp / 'cut.raw', tmp / 'x', commit)
        (tmp / 'short.raw').write_text('\n'.join((tmp / 'good0.raw').read_text().splitlines()[:-1]) + '\n')
        refuses(seal, tmp / 'short.raw', tmp / 'x', commit)
        for name, change in {'table': lambda h, r: h.update(inertia_sha256=str(h['share'])), 'twice': lambda h, r: h.update(share=0), 'some': lambda h, r: h.update(every=2), 'compiler': lambda h, r: h.update(rustc=f"rustc {h['share']}"), 'no compiler': lambda h, r: h.pop('rustc')}.items():
            refuses(join, make(name, change=change), tmp / 'x', commit, size)
        lost, bent, other = make('lost'), make('bent'), make('other', change=lambda h, r: r[0].update(rows={'x': 1 / 7}))
        (lost / '1.jsonl').unlink()
        refuses(join, lost, tmp / 'x', commit, size)
        (bent / '1.jsonl').write_text((bent / '1.jsonl').read_text().replace('0.33', '0.34'))
        refuses(join, bent, tmp / 'x', commit, size)
        join(other, f'{other}.joined', commit, size)
        refuses(same, f'{whole}.joined', f'{other}.joined')
        check_gather(tmp, commit)
        # batches 1 and 2 as one
        sizes = {1: 7, 2: 7}

        def second(name, **more):
            def change(head, rows):
                head.update(batch=2, **more)
                for r in rows:
                    r['number'] += 100 if name != 'overlap' else 0
            join(make(name, change=change), tmp / f'{name}.joined', commit, sizes)
            return tmp / f'{name}.joined'
        one, two = f'{whole}.joined', second('two')
        both(one, two, tmp / 'both', sizes)
        assert len((tmp / 'both').read_text().splitlines()) == 15
        for a, b in ((one, one), (two, one), (one, second('overlap')), (one, second('other table', inertia_sha256='y')), (one, second('other compiler', rustc='rustc 2'))):
            refuses(both, a, b, tmp / 'x', sizes)
        refuses(both, one, two, tmp / 'x', {1: 7, 2: 8})
        assert not (tmp / 'x').exists()
    print('ok')


def main():
    what, *rest = sys.argv[1:]
    if what == '--check':
        return check()
    try:
        found = {'seal': seal, 'join': join, 'gather': gather, 'both': both, 'same': same}[what](*rest)
    except Refused as why:
        raise SystemExit(f'refused: {why}')
    if found:
        print(f'{found} flights the same')


if __name__ == '__main__':
    main()
