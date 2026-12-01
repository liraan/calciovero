"""One-off read-only probe on StatsBomb open data (Serie A 2015/16, events
with each shot's freeze frame; free under the StatsBomb Public Data User
Agreement, with attribution; downloaded outside the repo): where the keeper
stands when a shot is struck, by the shooter's distance from the goal.

The engine imagines a keeper for a space it cannot see yet
(`read.rs::keeper_off`): 2 m off his line, up to 6 m as the ball comes
near. This reads what the source says, before anything is chosen.

    python -I tools/ds-reference/probes/statsbomb_keeper_depth.py ~/statsbomb-sa/events

StatsBomb's pitch is 120 x 80 yards, the shooting side attacking x = 120,
the goal's centre at (120, 40).
"""
import json
import math
import os
import statistics
import sys

YARD = 0.9144
BANDS = (0, 4, 6, 8, 10, 12, 14, 17, 20, 25, 30, 40)


def band(d):
    for lo, hi in zip(BANDS, BANDS[1:]):
        if lo <= d < hi:
            return f'{lo:2}-{hi:2} m'
    return None


def main(folder):
    rows = {}
    for name in sorted(os.listdir(folder)):
        with open(os.path.join(folder, name), encoding='utf-8') as f:
            events = json.load(f)
        for e in events:
            shot = e.get('shot')
            if not shot or shot.get('type', {}).get('name') != 'Open Play':
                continue
            frame = shot.get('freeze_frame') or []
            keepers = [p for p in frame if not p['teammate'] and p['position']['name'] == 'Goalkeeper']
            if len(keepers) != 1:
                continue
            sx, sy = e['location'][:2]
            kx, ky = keepers[0]['location'][:2]
            d = math.hypot(120 - sx, 40 - sy) * YARD
            # The keeper's distance from the goal's centre, and how far he
            # stands towards the shooter along the line from the goal to him.
            off = math.hypot(120 - kx, 40 - ky) * YARD
            ux, uy = (sx - 120) / max(d / YARD, 1e-9), (sy - 40) / max(d / YARD, 1e-9)
            along = ((kx - 120) * ux + (ky - 40) * uy) * YARD
            head = shot.get('body_part', {}).get('name') == 'Head'
            key = band(d)
            if key is None:
                continue
            rows.setdefault(key, []).append((off, along, d, head, shot.get('statsbomb_xg', 0.0),
                                             shot.get('outcome', {}).get('name') == 'Goal'))
    print('open-play shots with one keeper in the freeze frame, by distance of the shooter from the goal centre')
    print('band      shots  heads  keeper from goal centre (q1 / median / q3)  along the line to the shooter (median)  share of the way  goals%  xG mean')
    for key in sorted(rows):
        r = rows[key]
        offs = sorted(x[0] for x in r)
        along = statistics.median(x[1] for x in r)
        share = statistics.median(x[1] / x[2] for x in r)
        q = statistics.quantiles(offs, n=4) if len(offs) > 3 else [offs[0], offs[0], offs[-1]]
        goals = 100 * sum(x[5] for x in r) / len(r)
        xg = statistics.mean(x[4] for x in r)
        print(f'{key}  {len(r):5}  {sum(x[3] for x in r):5}    {q[0]:5.2f} / {q[1]:5.2f} / {q[2]:5.2f} m'
              f'                  {along:5.2f} m                         {share:5.2f}         {goals:5.1f}  {xg:5.3f}')


if __name__ == '__main__':
    main(sys.argv[1])
