"""One-off read-only probe on the raw Wyscout soccer-logs (Serie A 2017-18,
Pappalardo et al. 2019, CC BY 4.0, downloaded outside the repo as in
tools/ds-reference/README.md): what a ball delivered from a spot offers
next. For every pass, by the zone it is played from and its kind (open-play
cross, corner, free-kick cross, high pass, launch, other pass), the share
followed by a shot of the same side within a few seconds, before the other
side touches the ball. The source DD?-G (b) waits on
(`context/plans/L0-CALIBRATION.md`, "The aerial duels ..."): "the chance that
a ball delivered from a spot becomes a shot".

The window is not chosen here: the shares are printed for 5, 10 and 15
seconds side by side, so the reader sees how much the answer depends on it.

    python -I tools/ds-reference/probes/wyscout_deliveries.py ~/wyscout/events_Italy.json

Wyscout's positions are in percent of the pitch, from the acting side's own
goal (x 0) to the opponent's (x 100), y 0 to 100 across.
"""
import sys
from collections import Counter, defaultdict

sys.path.insert(0, __file__.rsplit('/', 1)[0].rsplit('\\', 1)[0])
from wyscout_touchline import events  # noqa: E402  (the same streaming reader)

KINDS = {
    'Cross': 'open-play cross',
    'Corner': 'corner',
    'Free kick cross': 'free-kick cross',
    'High pass': 'high pass',
    'Launch': 'launch',
}
WINDOWS = (5.0, 10.0, 15.0)


def zone(x, y):
    """The delivery's zone: depth band and flank or inside."""
    depth = 'own half' if x < 50 else 'middle third' if x < 67 else 'final third' if x < 83 else 'last 17%'
    side = 'flank' if y < 20 or y > 80 else 'inside'
    return depth, side


def main(path):
    count = Counter()
    shot = {w: Counter() for w in WINDOWS}
    matches = set()
    # The file is ordered by match: one match's halves at a time in memory.
    half = []
    key_now = None
    for e in events(path):
        k = (e['matchId'], e['matchPeriod'])
        if k != key_now:
            read_half(half, count, shot)
            half, key_now = [], k
        matches.add(e['matchId'])
        half.append(e)
    read_half(half, count, shot)
    n = len(matches)
    print(f'{n} matches. Per kind and zone of delivery: per match, then a shot of the same side within '
          + ', '.join(f'{w:.0f}' for w in WINDOWS) + ' s')
    for key in sorted(count):
        c = count[key]
        if c / n < 0.2:
            continue
        shares = '  '.join(f'{shot[w][key] * 100 / c:5.1f}%' for w in WINDOWS)
        print(f'  {key[0]:16} {key[1]:13} {key[2]:7} {c / n:6.2f}/match   {shares}')


def read_half(evs, count, shot):
    """Counts the deliveries of one half and the shots that follow them."""
    for i, e in enumerate(evs):
        if e.get('eventName') not in ('Pass', 'Free Kick'):
            continue
        sub = e.get('subEventName', '')
        if e.get('eventName') == 'Free Kick' and sub not in KINDS:
            continue
        kind = KINDS.get(sub, 'other pass')
        pos = e.get('positions') or []
        if not pos:
            continue
        key = (kind,) + zone(pos[0]['x'], pos[0]['y'])
        count[key] += 1
        team, t0 = e['teamId'], e['eventSec']
        # The first shot of the same side before the other side acts.
        # Duels are written for both sides, so they do not end it.
        for f in evs[i + 1:]:
            dt = f['eventSec'] - t0
            if dt > WINDOWS[-1]:
                break
            if f['teamId'] != team and f.get('eventName') != 'Duel':
                break
            if f['teamId'] == team and f.get('eventName') == 'Shot':
                for w in WINDOWS:
                    if dt <= w:
                        shot[w][key] += 1
                break


if __name__ == '__main__':
    main(sys.argv[1])
