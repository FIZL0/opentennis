#!/usr/bin/env python3
"""R15: decode challenge.csv (the user's own disc, from fixtures/xb) into the per-match table of the spec.
usage: r15_challenge_table.py challenge.csv message-list.pkl > table.md
(Shift-JIS csv; the pickle is the menu's message list, only used for the court names.)"""
import csv, io, sys, pickle
CHARS = ["Ashley","Cody","Jun","Kaito","Momoko","JJ","Carol","Big Chief","Miranda","Kent","Lola","Will","Gloria","Suzuki"]
BASE = [0, 14, 28, 33, 44, 58]            # first item of each category
msgs = pickle.load(open(sys.argv[2], "rb"))
courts = [(msgs[276+2*k] + " " + msgs[277+2*k]).replace("\x07\x7f", "") for k in range(11)]
def item(c, i):
    if c >= 99: return None
    n = BASE[c] + i
    if n < 14: return f"{CHARS[n]} (character, costumes 0-3)"
    if n < 28: return f"{CHARS[n-14]} costumes 5-8"
    if n < 33: return f"umpire {n-28}"
    if n < 44: return f"court {n-33} {courts[n-33]}"
    if n < 58: return f"{CHARS[n-44]} costume 4"
    return f"{CHARS[n-58]} costume 9"
rows = list(csv.reader(io.StringIO(open(sys.argv[1], "rb").read().decode("cp932"))))
data = [[int(x) for x in r[:39]] for r in rows if r and r[0].isdigit()]
STRAT = {0: "-", 1: "defensive", 2: "attacking"}   # the cell's 1/2 are stored swapped; named as the formation byte
print("| id | rank | wins to rank up | format | court | sets × games | needs cleared | rules | opponents (character, costume, strategy; weak) | rewards |")
print("|--:|--:|--:|---|---|---|---|---|---|---|")
for v in data:
    court = "random" if v[6] >= 99 else f"{v[6]} {courts[v[6]]}"
    need = ", ".join(str(x) for x in v[3:5] if x < 99) or "-"
    rules = []
    if v[9] < 99: rules.append(["beginners only", "up to intermediate", "experts only"][v[9]])
    if v[10] < 99: rules.append(f"handicap x{v[10]+1}")
    if v[13] < 99: rules.append("camera fixed")
    if v[14] < 99: rules.append("shot markers off")
    opps = []
    for g in range(3):
        c = v[15+8*g:23+8*g]
        if c[0] >= 99: continue
        s = f"{CHARS[c[0] % 14]} (row {c[0]}), costume {'any' if c[2] >= 99 else c[2]}, {STRAT.get(c[1], c[1])}"
        if c[4] != c[0] and c[4] < 99: s += f"; weak row {c[4]}"
        opps.append(s)
    rew = [x for x in (item(v[11], v[12]),) if x]
    print(f"| {v[0]} | {v[1]} | {v[2] or '-'} | {'doubles' if v[5] else 'singles'} | {court} | {v[7]} × {v[8]} | {need} | {', '.join(rules) or '-'} | {' / '.join(opps)} | {', '.join(rew) or '-'} |")
