"""One-off read-only probe on StatsBomb open data with 360 freeze frames
(1. Bundesliga 2023/24; StatsBomb Public Data User Agreement, with
attribution; downloaded outside the repo): how free the men ahead of the
ball are when a pass is played. Option (a) of DD?-G, the receiver's room
(`context/plans/L0-CALIBRATION.md`, "Where the play lives").

For every open-play pass with a freeze frame, by the zone of the ball (the
same thirds and flank fifth as `wyscout_choice_by_zone.py`):

- every team-mate of the passer seen ahead of the ball by more than 5 m:
  the distance to the nearest opponent seen (median, and the share beyond
  5 m and 10 m);
- the forward passes (more than 5 m along the length): the same distance
  for the team-mate nearest the pass's end, the man it was meant for.

The frame shows only the men in the camera's view (`visible_area`): a man
out of view is not counted, ahead or as an opponent; the distances are
therefore an upper bound where the view is narrow. To compare like with
like, both this probe and the engine's (`examples/receiver_room_probe.rs`)
count only the men within WINDOW_M of the ball. Coordinates in yards,
120 x 80, the passer's side attacking x = 120.

    python -I tools/ds-reference/probes/statsbomb_receiver_room.py ~/statsbomb-360
"""
import json
import math
import os
import statistics
import sys
from collections import defaultdict

YARD = 0.9144
# Only the men within this distance of the ball, on both sides of the
# comparison: the camera's view is about this wide around the ball.
WINDOW_M = 35.0


def zone(x, y):
    depth = 'own third' if x < 40 else 'middle third' if x < 80 else 'final third'
    side = 'flank' if y < 16 or y > 64 else 'inside'
    return depth, side


def main(folder):
    ahead = defaultdict(list)
    receiver = defaultdict(list)
    passes = 0
    for name in sorted(os.listdir(os.path.join(folder, 'three-sixty'))):
        with open(os.path.join(folder, 'three-sixty', name), encoding='utf-8') as f:
            frames = {fr['event_uuid']: fr for fr in json.load(f)}
        with open(os.path.join(folder, 'events', name), encoding='utf-8') as f:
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
            passes += 1
            bx, by = e['location'][:2]
            ex, ey = p['end_location'][:2]
            z = zone(bx, by)
            def near(q):
                return math.hypot(q['location'][0] - bx, q['location'][1] - by) * YARD <= WINDOW_M

            mates = [q['location'] for q in fr['freeze_frame'] if q['teammate'] and not q.get('actor') and near(q)]
            opps = [q['location'] for q in fr['freeze_frame'] if not q['teammate'] and near(q)]
            if not opps:
                continue

            def room(at):
                return min(math.hypot(at[0] - o[0], at[1] - o[1]) for o in opps) * YARD

            for m in mates:
                if (m[0] - bx) * YARD > 5:
                    ahead[z].append(room(m))
            if (ex - bx) * YARD > 5 and mates:
                target = min(mates, key=lambda m: math.hypot(m[0] - ex, m[1] - ey))
                receiver[z].append(room(target))
    print(f'{passes} open-play passes with a freeze frame')
    print('zone of the ball        mates ahead: n  median room  >5 m  >10 m  | forward pass receiver: n  median room  >5 m')
    for z in sorted(ahead):
        a, r = ahead[z], receiver[z]
        s = lambda v, k: 100 * sum(x > k for x in v) / max(len(v), 1)
        print(f'{z[0]:12} {z[1]:7}  {len(a):7}  {statistics.median(a):6.2f} m  {s(a, 5):5.1f}%  {s(a, 10):5.1f}%  |'
              f'  {len(r):6}  {statistics.median(r) if r else 0:6.2f} m  {s(r, 5):5.1f}%')


if __name__ == '__main__':
    main(sys.argv[1])
