import sys  # usage: python3 tools/extract_fcc_templates.py DA-25-12A1.txt (CR line endings converted to LF)
import re, json
lines = open(sys.argv[1], encoding='utf-8').read().split('\n')
start = next(i for i,l in enumerate(lines) if l.strip()=='English Templates')
NAMES = ["Tornado Emergency","Tornado Warning","Flash Flood Emergency","Flash Flood Warning","Severe Thunderstorm Warning","Snow Squall Warning","Dust Storm Warning","Hurricane Warning","Storm Surge Warning","Extreme Wind Warning","Test Alert","Tsunami Warning","Earthquake Warning","Boil Water Advisory","911 Outage Alert","Avalanche Warning","Fire Warning","Hazardous Materials Warning"]
VOC=set(w for n in NAMES for w in n.split())
langs = {}; order={}
cur_lang=None; cur=None; pending=[]
for l in lines[start:]:
    s=l.strip()
    if s in ("APPENDIX D","Multilingual Templates","Template","Revised Templates") : continue
    m=re.match(r'^(.*) Templates$', s)
    if m:
        cur_lang=m.group(1); cur=None; pending=[]
        if cur_lang!='American Sign Language': langs[cur_lang]={}; order[cur_lang]=[]
        else: cur_lang=None
        continue
    if cur_lang is None or not s or (re.fullmatch(r"\d+", s) and s!="911"): continue
    if all(w in VOC for w in s.split()):
        pending += s.split(); continue
    if pending:
        name=' '.join(pending); pending=[]
        assert name in NAMES, (cur_lang,name)
        cur=name; langs[cur_lang][cur]=""; order[cur_lang].append(cur)
    langs[cur_lang][cur] = (langs[cur_lang][cur]+" "+s).strip()
E=langs['English']
for L,d in langs.items():
    miss=[n for n in NAMES if n not in d]
    print(L, len(d), "missing", miss, "order-diff" if order[L]!=NAMES else "")
    for n,t in d.items():
        ph=sorted(set(re.findall(r'\[ ?[A-Z ]+ ?\]', t)))
        eph=sorted(set(re.findall(r'\[[A-Z ]+\]', E[n])))
        if ph!=eph: print("  PH", n, ph, eph)
json.dump({"names":NAMES,"langs":langs}, open('data/fcc-templates.json','w'), ensure_ascii=False, indent=1)
