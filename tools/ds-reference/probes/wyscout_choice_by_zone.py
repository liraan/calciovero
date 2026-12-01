"""One-off read-only probe on the raw Wyscout soccer-logs (Serie A 2017-18,
Pappalardo et al. 2019, CC BY 4.0, downloaded outside the repo as in
tools/ds-reference/README.md): what the man on the ball chooses, by zone.

The same zones and the same kinds as the engine's decision trace
(`context/plans/L0-CALIBRATION.md`, "The four uncovered as effects"): the
pitch in thirds of its length from the acting side's own goal, flank the
outer fifth of its width on either side. The kinds, by Wyscout's own
labels (its definitions, not the engine's):

    P  a ground pass (Simple pass, Head pass)
    L  a ball in the air (High pass, Launch, Cross)
    X  of which a cross (Cross)
    T  a pass behind the line (Smart pass)
    S  a shot
    K  a clearance

Carries are left out: Wyscout writes only some of them (Acceleration, the
take-on's duel), the engine none as an act. Open play only: set pieces
(Free Kick events) are left out, as the engine probe leaves out the pass
that takes a restart (`examples/choice_zone_probe.rs`).

    python -I tools/ds-reference/probes/wyscout_choice_by_zone.py ~/wyscout/events_Italy.json
"""
import sys
from collections import Counter, defaultdict

sys.path.insert(0, __file__.rsplit('/', 1)[0].rsplit('\\', 1)[0])
from wyscout_touchline import events  # noqa: E402  (the same streaming reader)

KINDS = {
    ('Pass', 'Simple pass'): 'P',
    ('Pass', 'Head pass'): 'P',
    ('Pass', 'High pass'): 'L',
    ('Pass', 'Launch'): 'L',
    ('Pass', 'Cross'): 'X',
    ('Pass', 'Smart pass'): 'T',
    ('Shot', 'Shot'): 'S',
    ('Others on the ball', 'Clearance'): 'K',
}
ORDER = 'PLXTSK'


def zone(x, y):
    depth = 'own third' if x < 100 / 3 else 'middle third' if x < 200 / 3 else 'final third'
    side = 'flank' if y < 20 or y > 80 else 'inside'
    return depth, side


def main(path):
    count = defaultdict(Counter)
    # Where the passes go (P, L, X, T), by zone: forward, across, back, by
    # more than 5 m along the length (Wyscout's percent: 105 m pitch).
    way = defaultdict(Counter)
    done = defaultdict(Counter)
    matches = set()
    for e in events(path):
        matches.add(e['matchId'])
        kind = KINDS.get((e.get('eventName'), e.get('subEventName')))
        pos = e.get('positions') or []
        if kind is None or not pos:
            continue
        z = zone(pos[0]['x'], pos[0]['y'])
        count[z][kind] += 1
        if kind in 'PLXT' and len(pos) > 1:
            dx = (pos[1]['x'] - pos[0]['x']) * 1.05
            w = 'forward' if dx > 5 else 'back' if dx < -5 else 'across'
            way[z][w] += 1
            # Tag 1801: accurate (Wyscout's own definition).
            if any(tag['id'] == 1801 for tag in e.get('tags', [])):
                done[z][w] += 1
    n = len(matches)
    print(f'{n} matches; per zone, the share of each choice (L includes X)')
    print('zone                    per match   ' + '      '.join(ORDER))
    for z in sorted(count):
        c = count[z]
        total = sum(c.values())
        shares = {k: 100 * c[k] / total for k in ORDER}
        shares['L'] += shares['X']
        print(f'{z[0]:12} {z[1]:7} {total / n:9.1f}   ' + ' '.join(f'{shares[k]:5.1f}%' for k in ORDER))
    print('the passes, by zone: forward / across / back (more than 5 m along the length)')
    for z in sorted(way):
        w = way[z]
        t = sum(w.values())
        print(f'{z[0]:12} {z[1]:7}   ' + '  '.join(f'{100 * w[k] / t:5.1f}%' for k in ('forward', 'across', 'back'))
              + '   complete: ' + '  '.join(f'{k} {100 * done[z][k] / max(w[k], 1):5.1f}%' for k in ('forward', 'across', 'back')))


if __name__ == '__main__':
    main(sys.argv[1])
