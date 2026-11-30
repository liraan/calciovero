"""One-off read-only probe on the raw Wyscout soccer-logs (Serie A 2017-18,
Pappalardo et al. 2019, CC BY 4.0, downloaded outside the repo as in
tools/ds-reference/README.md). Streams the one-line JSON so it fits in little
memory. Prints: the act before each throw-in, where the ground duels happen
and how often the ball goes out right after one, by distance from the
touchline, and where the on-ball open-play events are.

    python -I tools/ds-reference/probes/wyscout_touchline.py ~/wyscout/events_Italy.json
"""
import json
import sys
from collections import Counter

DEC = json.JSONDecoder()
GROUND = {'Ground defending duel', 'Ground attacking duel', 'Ground loose ball duel'}
BINS = ['<5', '5-10', '10-20', '>20']


def events(path):
    with open(path, encoding='utf-8') as f:
        buf = f.read(1 << 20)
        pos = buf.index('[') + 1
        while True:
            while pos < len(buf) and buf[pos] in ' ,\n\r\t':
                pos += 1
            if pos < len(buf) and buf[pos] == ']':
                return
            try:
                obj, end = DEC.raw_decode(buf, pos)
            except json.JSONDecodeError:
                more = f.read(1 << 20)
                if not more:
                    return
                buf = buf[pos:] + more
                pos = 0
                continue
            yield obj
            pos = end
            if pos > (1 << 20):
                buf = buf[pos:]
                pos = 0


def lane(e):
    y = e['positions'][0]['y'] * 0.68
    d = min(y, 68 - y)
    return '<5' if d < 5 else '5-10' if d < 10 else '10-20' if d < 20 else '>20'


def main(path):
    matches = set()
    origin, throws = Counter(), 0
    duel_at, duel_out, duels = Counter(), Counter(), 0
    play_at, plays = Counter(), 0
    prev, pending = None, None
    for e in events(path):
        matches.add(e['matchId'])
        if e['eventId'] == 5:  # interruption (ball out of the field): not an act
            continue
        if e['subEventName'] == 'Throw in':
            throws += 1
            same = prev is not None and prev['matchId'] == e['matchId']
            origin[f"{prev['eventName']}/{prev['subEventName']}" if same else 'none'] += 1
        if pending is not None and e['subEventName'] not in GROUND:
            if e['subEventName'] == 'Throw in' and e['matchId'] == pending['matchId']:
                duel_out[pending['_lane']] += 1
            pending = None
        if e['subEventName'] in GROUND and e['positions']:
            duels += 1
            e['_lane'] = lane(e)
            duel_at[e['_lane']] += 1
            pending = e
        if e['eventId'] != 3 and e['positions']:
            play_at[lane(e)] += 1
            plays += 1
        prev = e
    n = len(matches)
    print(f'matches {n}, throw-ins {throws / n:.2f}/match; the act before:')
    for k, v in origin.most_common(12):
        print(f'  {k:45} {100 * v / throws:6.2f}%  {v / n:5.2f}/match')
    print(f'ground duel rows {duels / n:.2f}/match (both contestants)')
    for k in BINS:
        print(f'  {k:6} m from the touchline {100 * duel_at[k] / duels:6.2f}%,'
              f' then a throw-in {100 * duel_out[k] / duel_at[k]:6.2f}%')
    print('on-ball open-play events, from the touchline:')
    for k in BINS:
        print(f'  {k:6} m {100 * play_at[k] / plays:6.2f}%')


def flank_passes(path):
    """Accurate passes from tenth k (folded on the nearer touchline) that
    reach the outer tenth of their own side."""
    def tenth(y):
        d = min(y, 100 - y)
        return min(int(d / 10), 4) + 1
    frm, out = Counter(), Counter()
    for e in events(path):
        if e['eventId'] != 8 or not any(t['id'] == 1801 for t in e['tags']):
            continue
        if len(e['positions']) < 2:
            continue
        a, b = e['positions'][0]['y'], e['positions'][1]['y']
        k = tenth(a)
        frm[k] += 1
        if (a < 50) == (b < 50) and tenth(b) == 1:
            out[k] += 1
    print('real: accurate passes from tenth k reaching the outer tenth of its side')
    for k in range(1, 6):
        print(f'  from tenth {k}: {100 * out[k] / frm[k]:6.2f}% of {frm[k]}')


if __name__ == '__main__':
    main(sys.argv[1])
    flank_passes(sys.argv[1])
