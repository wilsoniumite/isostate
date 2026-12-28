"""keep.py OUTPUT [FOLDER]: what a builder and the second reader handed in, out of the output of a workflow (mend.js, missing-pieces.js), as one page for each piece in FOLDER
(.claude/reports). Without FOLDER it is only printed."""
import json, sys
t = json.load(open(sys.argv[1], encoding='utf-8'))
r = t['result'] if isinstance(t, dict) and 'result' in t else t
if isinstance(r, str): r = json.loads(r)
sys.stdout.reconfigure(encoding='utf-8')
for x in r if isinstance(r, list) else [r]:
    name = x.get('piece') or x['name'].replace('-', '_')
    out = ['# ' + name.replace('_', ' '), '']
    def put(d):
        for k, v in d.items():
            out.append('**' + k.replace('_', ' ') + '**'); out.append('')
            if isinstance(v, list): out.extend('- ' + (i if isinstance(i, str) else json.dumps(i, ensure_ascii=False)) for i in v)
            else: out.append(str(v))
            out.append('')
    out += ['## What the builder said', '']; put(x['built'])
    seen = x.get('eyes') or x.get('seen') or {k: v for k, v in x.items() if k not in ('built', 'piece', 'name', 'eyes', 'seen')}
    if seen: out += ['## What the second pair of eyes said', '']; put(seen)
    if len(sys.argv) < 3: print('\n'.join(out)); continue
    p = f'{sys.argv[2]}/{name}.md'
    open(p, 'w', encoding='utf-8', newline='\n').write('\n'.join(out)); print(p, len('\n'.join(out)))
