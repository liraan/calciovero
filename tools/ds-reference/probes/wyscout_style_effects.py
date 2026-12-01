"""One-off read-only probe on the raw Wyscout soccer-logs (Serie A 2017-18,
Pappalardo et al. 2019, CC BY 4.0, downloaded outside the repo as in
tools/ds-reference/README.md): what a side's way of playing does to the
match, so that the engine's tactics (DD-122: block height x width) can be
compared by their effects, not only by the levels of the metrics.

No source labels a side's block or width. They are measured from how it
played, per side and match (the side's own frame, x 0 at its own goal):

    block   the mean depth of its defensive acts (ground defending duels and
            interceptions), m from its own goal: a higher block wins the
            ball higher up;
    width   the mean distance from the long axis of its open-play passes, m.

Each side-match is put in the third of the 760 it falls in for each
measure, and for each third the mean of what it did and what it let the
other side do. The thirds are read side by side, high against low, wide
against narrow: the slope is what the engine's tactic is compared with
(`examples/tactic_effects_probe.rs`).

A side's way of playing goes with its quality (a strong side presses
higher and keeps the ball); the slopes mix the two, and are read with that
caveat.

    python -I tools/ds-reference/probes/wyscout_style_effects.py ~/wyscout/events_Italy.json
"""
import sys
from collections import defaultdict
from statistics import mean

sys.path.insert(0, __file__.rsplit('/', 1)[0].rsplit('\\', 1)[0])
from wyscout_touchline import events  # noqa: E402  (the same streaming reader)

LENGTH_M, WIDTH_M = 105.0, 68.0
EFFECTS = ('crosses', 'final_third_share', 'forward_share', 'shots', 'goals', 'against_shots', 'against_goals',
           'recoveries_high')


def tags(e):
    return {t['id'] for t in e.get('tags', [])}


def main(path):
    side = defaultdict(lambda: defaultdict(float))
    lists = defaultdict(lambda: defaultdict(list))
    teams_of = defaultdict(set)
    for e in events(path):
        k = (e['matchId'], e['teamId'])
        teams_of[e['matchId']].add(e['teamId'])
        pos = e.get('positions') or []
        if not pos:
            continue
        x, y = pos[0]['x'] * LENGTH_M / 100, pos[0]['y'] * WIDTH_M / 100
        name, sub, tg = e.get('eventName'), e.get('subEventName'), tags(e)
        if (name == 'Duel' and sub == 'Ground defending duel') or 1401 in tg:
            lists[k]['def_x'].append(x)
            if x > LENGTH_M * 2 / 3:
                side[k]['recoveries_high'] += 1
        if name == 'Pass':
            lists[k]['width'].append(abs(y - WIDTH_M / 2))
            side[k]['passes'] += 1
            if x > LENGTH_M * 2 / 3:
                side[k]['final_third'] += 1
            if sub == 'Cross':
                side[k]['crosses'] += 1
            if len(pos) > 1 and (pos[1]['x'] - pos[0]['x']) * LENGTH_M / 100 > 5:
                side[k]['forward'] += 1
        if name == 'Shot':
            side[k]['shots'] += 1
            if 101 in tg:
                side[k]['goals'] += 1
    rows = []
    for (match, team), s in side.items():
        other = [t for t in teams_of[match] if t != team]
        if not other or not lists[(match, team)]['def_x']:
            continue
        o = side[(match, other[0])]
        rows.append({
            'block': mean(lists[(match, team)]['def_x']),
            'width': mean(lists[(match, team)]['width']),
            'crosses': s['crosses'],
            'final_third_share': 100 * s['final_third'] / max(s['passes'], 1),
            'forward_share': 100 * s['forward'] / max(s['passes'], 1),
            'shots': s['shots'],
            'goals': s['goals'],
            'against_shots': o['shots'],
            'against_goals': o['goals'],
            'recoveries_high': s['recoveries_high'],
        })
    print(f'{len(rows)} side-matches')
    for measure, names in (('block', ('low', 'mid', 'high')), ('width', ('narrow', 'normal', 'wide'))):
        rows.sort(key=lambda r: r[measure])
        n = len(rows)
        thirds = [rows[:n // 3], rows[n // 3:2 * n // 3], rows[2 * n // 3:]]
        print(f'\nby {measure} (thirds of the side-matches)')
        print(f'{"":8} {measure + " m":>8} ' + ' '.join(f'{e:>17}' for e in EFFECTS))
        for name, t in zip(names, thirds):
            print(f'{name:8} {mean(r[measure] for r in t):8.1f} ' + ' '.join(f'{mean(r[e] for r in t):17.2f}' for e in EFFECTS))


if __name__ == '__main__':
    main(sys.argv[1])
