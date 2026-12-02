"""One-off read-only probe on the raw Wyscout soccer-logs (Serie A 2017-18,
Pappalardo et al. 2019, CC BY 4.0, downloaded outside the repo as in
tools/ds-reference/README.md): what the ball is worth where it is, and how
the will to go forward changes with the score and the minute.

1. **The value of a possession by zone.** A possession is the run of a
   side's events until the other side acts (the other side's duels, written
   for both, do not end it). For every act of the side, by the zone it is
   played from (a tenth of the length from the side's own goal; flank the
   outer fifth of the width), the share of those acts after which the same
   possession has a shot, and a goal.
2. **Forward by the score and the minute.** For every open-play pass, the
   share played forward by more than 5 m, by the passing side's score
   (ahead, level, behind) and by the time (the first 75 minutes, the last
   15 and added time of the second half).

Both are read before anything is chosen, as the declared source of what a
space is worth (`context/plans/L0-CALIBRATION.md`, "Where the play lives")
and of how a plan and the moment weigh a risk.

    python -I tools/ds-reference/probes/wyscout_possession_value.py ~/wyscout/events_Italy.json
"""
import sys
from collections import Counter, defaultdict

sys.path.insert(0, __file__.rsplit('/', 1)[0].rsplit('\\', 1)[0])
from wyscout_touchline import events  # noqa: E402  (the same streaming reader)

LENGTH_M = 105.0


def tags(e):
    return {t['id'] for t in e.get('tags', [])}


def main(path):
    acts = Counter()
    shot_after = Counter()
    goal_after = Counter()
    fwd = defaultdict(Counter)
    half = []
    key_now = None

    def read_half(evs):
        # Possessions: runs of the same team, the other side's duels kept.
        poss, cur, team = [], [], None
        for e in evs:
            if e['teamId'] != team and e.get('eventName') != 'Duel':
                if cur:
                    poss.append((team, cur))
                cur, team = [], e['teamId']
            if e['teamId'] == team:
                cur.append(e)
        if cur:
            poss.append((team, cur))
        for team, p in poss:
            shots = [i for i, e in enumerate(p) if e.get('eventName') == 'Shot']
            goals = [i for i, e in enumerate(p) if e.get('eventName') == 'Shot' and 101 in tags(e)]
            for i, e in enumerate(p):
                pos = e.get('positions') or []
                if not pos or e.get('eventName') in ('Duel', 'Foul', 'Offside'):
                    continue
                x, y = pos[0]['x'], pos[0]['y']
                tenth = min(int(x // 10), 9)
                side = 'flank' if y < 20 or y > 80 else 'inside'
                k = (tenth, side)
                acts[k] += 1
                if any(s >= i for s in shots):
                    shot_after[k] += 1
                if any(g >= i for g in goals):
                    goal_after[k] += 1

    score = defaultdict(int)
    match_now = None
    for e in events(path):
        if e['matchId'] != match_now:
            score = defaultdict(int)
            match_now = e['matchId']
        k = (e['matchId'], e['matchPeriod'])
        if k != key_now:
            read_half(half)
            half, key_now = [], k
        half.append(e)
        tg = tags(e)
        name = e.get('eventName')
        if name == 'Pass':
            pos = e.get('positions') or []
            if len(pos) > 1:
                team = e['teamId']
                others = [s for t, s in score.items() if t != team]
                diff = score[team] - (others[0] if others else 0)
                state = 'ahead' if diff > 0 else 'behind' if diff < 0 else 'level'
                late = e['matchPeriod'] == '2H' and e['eventSec'] >= 30 * 60
                when = 'last 15 + added' if late else 'first 75'
                dx = (pos[1]['x'] - pos[0]['x']) * LENGTH_M / 100
                fwd[(state, when)]['all'] += 1
                if dx > 5:
                    fwd[(state, when)]['fwd'] += 1
        if name == 'Shot' and 101 in tg:
            score[e['teamId']] += 1
        if 102 in tg:  # own goal: to the other side
            score[('og', e['teamId'])] += 0
    read_half(half)

    print('1. the value of a possession by zone (a tenth of the length from the own goal)')
    print('tenth   side     acts      shot after  goal after')
    for k in sorted(acts):
        a = acts[k]
        print(f'{k[0] * 10:3}-{k[0] * 10 + 10:3}% {k[1]:7} {a:8}   {100 * shot_after[k] / a:6.2f}%    {100 * goal_after[k] / a:6.3f}%')
    print('\n2. forward passes (> 5 m) by the passing side\'s score and the time')
    for k in sorted(fwd):
        c = fwd[k]
        print(f'  {k[0]:7} {k[1]:16} {c["all"]:7} passes   forward {100 * c["fwd"] / c["all"]:5.1f}%')


if __name__ == '__main__':
    main(sys.argv[1])
