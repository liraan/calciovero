"""Season realism, real side (decision Y): the Serie A seasons of
openfootball/football.json (CC0 1.0, public domain), downloaded outside the
repo:

    for y in 2013-14 ... 2023-24:
        curl -L -o ~/openfootball/it1-$y.json \
          https://raw.githubusercontent.com/openfootball/football.json/master/$y/it.1.json

    python -I tools/ds-reference/probes/openfootball_seasons.py ~/openfootball \
        L1-season/reference/serie-a-seasons.json

Per season, from the results only (3 points a win, 1 a draw, no penalty
deductions, as the engine's table): the champion's and the last club's
points, the share of home wins, draws and away wins, goals per match.
"""
import json
import pathlib
import statistics
import sys


def season(path):
    data = json.loads(pathlib.Path(path).read_text(encoding='utf-8'))
    points, n, home, draw, away, goals = {}, 0, 0, 0, 0, 0
    for m in data['matches']:
        ft = (m.get('score') or {}).get('ft')
        if not ft:
            continue
        h, a = ft
        n += 1
        goals += h + a
        t1, t2 = m['team1'], m['team2']
        points.setdefault(t1, 0)
        points.setdefault(t2, 0)
        if h > a:
            home += 1
            points[t1] += 3
        elif h < a:
            away += 1
            points[t2] += 3
        else:
            draw += 1
            points[t1] += 1
            points[t2] += 1
    table = sorted(points.values(), reverse=True)
    return {
        'name': data['name'],
        'matches': n,
        'first_points': table[0],
        'last_points': table[-1],
        'home_win_share': home / n,
        'draw_share': draw / n,
        'away_win_share': away / n,
        'goals_per_match': goals / n,
    }


def main(folder, out):
    seasons = [season(p) for p in sorted(pathlib.Path(folder).glob('it1-*.json'))]
    keys = ['first_points', 'last_points', 'home_win_share', 'draw_share',
            'away_win_share', 'goals_per_match']
    summary = {k: {'mean': statistics.mean(s[k] for s in seasons),
                   'sd': statistics.stdev(s[k] for s in seasons)} for k in keys}
    doc = {
        'source': 'openfootball/football.json, Serie A (it.1), CC0 1.0',
        'url': 'https://github.com/openfootball/football.json',
        'note': 'Points from results only (no penalty deductions), as the engine table.',
        'seasons': seasons,
        'summary': summary,
    }
    pathlib.Path(out).write_text(json.dumps(doc, indent=2) + '\n', encoding='utf-8')
    for k in keys:
        print(f"{k:16} {summary[k]['mean']:8.3f} ± {summary[k]['sd']:.3f}")


if __name__ == '__main__':
    main(sys.argv[1], sys.argv[2])
