"""One-off read-only probe on StatsBomb open data (the 1. Bundesliga 2023/24
matches with 360 freeze frames, and the Serie A 2015/16 events; StatsBomb
Public Data User Agreement, with attribution; downloaded outside the repo):
how a real side defends the lanes and the counter, and how many shots are
blocked. The maintainer's questions of 2026-12-02 (preventive marking,
passing-lane cover, anticipation, blocks).

1. **The lane.** For every open-play pass with a freeze frame: how many
   opponents seen stand within 2 m of the pass's line, between the passer
   and its end (the lane cover), and whether the pass is complete.
2. **Preventive marking.** For every open-play pass in the passer's
   attacking half: for each opponent seen in the passer's own half (the men
   left up for the counter), the distance to the nearest of the passer's
   team-mates seen (the man marking him while his side attacks); median and
   the share within 5 m.
3. **Blocks.** Of all shots (Serie A 2015/16 events), the share blocked.

Only the men in the camera's view are counted (the 360 frames); the engine's
side (`examples/defending_shape_probe.rs`) counts the same window, 35 m
around the ball. Coordinates in yards, 120 x 80, the passer's side
attacking x = 120.

    python -I tools/ds-reference/probes/statsbomb_defending_shape.py ~/statsbomb-360 ~/statsbomb-sa/events
"""
import json
import math
import os
import statistics
import sys

YARD = 0.9144
WINDOW_M = 35.0
LANE_M = 2.0


def lane_men(p0, p1, opps):
    (x0, y0), (x1, y1) = p0, p1
    dx, dy = x1 - x0, y1 - y0
    L2 = dx * dx + dy * dy
    if L2 == 0:
        return 0
    n = 0
    for (ox, oy) in opps:
        t = ((ox - x0) * dx + (oy - y0) * dy) / L2
        if 0.05 < t < 0.95:
            px, py = x0 + t * dx, y0 + t * dy
            if math.hypot(ox - px, oy - py) * YARD <= LANE_M:
                n += 1
    return n


def main(folder360, folder_sa):
    lanes = {0: [0, 0], 1: [0, 0], 2: [0, 0]}
    prevent = []
    for name in sorted(os.listdir(os.path.join(folder360, 'three-sixty'))):
        with open(os.path.join(folder360, 'three-sixty', name), encoding='utf-8') as f:
            frames = {fr['event_uuid']: fr for fr in json.load(f)}
        with open(os.path.join(folder360, 'events', name), encoding='utf-8') as f:
            events = json.load(f)
        for e in events:
            if e.get('type', {}).get('name') != 'Pass':
                continue
            p = e['pass']
            if p.get('type', {}).get('name') in ('Corner', 'Free Kick', 'Goal Kick', 'Kick Off', 'Throw-in'):
                continue
            fr = frames.get(e['id'])
            if not fr:
                continue
            bx, by = e['location'][:2]

            def near(q):
                return math.hypot(q['location'][0] - bx, q['location'][1] - by) * YARD <= WINDOW_M

            opps = [q['location'] for q in fr['freeze_frame'] if not q['teammate'] and near(q)]
            mates = [q['location'] for q in fr['freeze_frame'] if q['teammate'] and near(q)]
            n = min(lane_men((bx, by), p['end_location'][:2], opps), 2)
            complete = 'outcome' not in p
            lanes[n][0] += 1
            lanes[n][1] += int(complete)
            if bx > 60:
                for o in opps:
                    if o[0] < 60 and mates:
                        prevent.append(min(math.hypot(o[0] - m[0], o[1] - m[1]) for m in mates) * YARD)
    print('1. opponents within 2 m of the pass line (open play, 360 frames)')
    total = sum(v[0] for v in lanes.values())
    for n, (c, done) in lanes.items():
        print(f'  {n}{"+" if n == 2 else " "} men in the lane: {100 * c / total:5.1f}% of the passes, complete {100 * done / max(c, 1):5.1f}%')
    if prevent:
        print('2. preventive marking: the men left in the passer\'s own half while he attacks,')
        print(f'   distance to the nearest team-mate of the passer: median {statistics.median(prevent):.1f} m,'
              f' within 5 m {100 * sum(d <= 5 for d in prevent) / len(prevent):.1f}% ({len(prevent)} cases)')
    shots = blocked = 0
    for name in os.listdir(folder_sa):
        with open(os.path.join(folder_sa, name), encoding='utf-8') as f:
            for e in json.load(f):
                if e.get('type', {}).get('name') == 'Shot' and e['shot'].get('type', {}).get('name') == 'Open Play':
                    shots += 1
                    blocked += int(e['shot'].get('outcome', {}).get('name') == 'Blocked')
    print(f'3. open-play shots blocked (Serie A 2015/16, 100 matches): {100 * blocked / max(shots, 1):.1f}% of {shots}')


if __name__ == '__main__':
    main(sys.argv[1], sys.argv[2])
