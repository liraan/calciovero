"""One-off read-only probe on the raw Wyscout soccer-logs (Serie A 2017-18,
Pappalardo et al. 2019, CC BY 4.0, downloaded outside the repo as in
tools/ds-reference/README.md): where the aerial duels come from. For every
air duel (one per contest: Wyscout writes a row for each player, the second
row of a pair is not a new contest), the last pass-like act before it; and,
for each kind of high ball, how often the next act is an air duel.

    python -I tools/ds-reference/probes/wyscout_aerials.py ~/wyscout/events_Italy.json
"""
import sys
from collections import Counter

sys.path.insert(0, __file__.rsplit('/', 1)[0].rsplit('\\', 1)[0])
from wyscout_touchline import events  # noqa: E402  (the same streaming reader)

HIGH = {
    'High pass': 'high pass',
    'Launch': 'launch',
    'Cross': 'open-play cross',
    'Corner': 'corner',
    'Goal kick': 'goal kick',
    'Free kick cross': 'free-kick cross',
    'Throw in': 'throw-in',
    'Clearance': 'clearance',
}


def main(path):
    matches = set()
    kinds = Counter()
    then_air = Counter()
    origin = Counter()
    duels = 0
    prev = None
    last_kind = None
    prev_air = None
    for e in events(path):
        matches.add(e['matchId'])
        sub = e.get('subEventName', '')
        if sub == 'Air duel':
            # The second row of the same contest (same match, same second).
            key = (e['matchId'], round(e['eventSec'], 1))
            if key != prev_air:
                duels += 1
                origin[last_kind or 'other'] += 1
                if prev is not None and prev.get('subEventName') in HIGH:
                    then_air[HIGH[prev['subEventName']]] += 1
            prev_air = key
        else:
            if sub in HIGH:
                kinds[HIGH[sub]] += 1
                last_kind = HIGH[sub]
            elif e.get('eventName') == 'Pass':
                last_kind = 'other pass'
            prev = e
    n = len(matches)
    print(f'{n} matches, air duels (contests) {duels / n:.2f}/match')
    print('high balls per match, and the share whose next act is an air duel:')
    for k, c in kinds.most_common():
        print(f'  {k:16} {c / n:6.2f}/match  then air duel {then_air[k] * 100 / max(c, 1):5.1f}%')
    print('the last pass-like act before an air duel:')
    for k, c in origin.most_common():
        print(f'  {k:16} {c * 100 / max(duels, 1):5.1f}%  ({c / n:.2f}/match)')


if __name__ == '__main__':
    main(sys.argv[1])
