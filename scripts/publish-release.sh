#!/usr/bin/env bash
# Publishes a release prepared by scripts/make-release.ps1 on the update repository. PUBLIC: every installed WinTahoe offers it.
#   bash scripts/publish-release.sh 1.1 target/publication/v1.1
# The GitHub login comes from git's credential manager and is never printed.
set -e
V=$1; D=$2; R=Valxor/WinTahoe_Update; A=https://api.github.com/repos/$R
T=$(printf 'protocol=https\nhost=github.com\n\n' | git credential fill 2>/dev/null | sed -n 's/^password=//p')
H=$(mktemp); printf 'header = "Authorization: Bearer %s"\n' "$T" > "$H"; trap 'rm -f "$H"' EXIT; unset T
B=$(python -X utf8 - "$V" "$D/update.json" <<'P'
import json,sys
v=next(x for x in json.load(open(sys.argv[2],encoding='utf-8'))['changelog'] if x['version']==sys.argv[1])
t=lambda x: x if isinstance(x,str) else x['en']
b=t(v.get('title',''))+'\n'
for k,n in (('new','New'),('improved','Improved'),('fixed','Fixed')):
    if v.get(k): b+=f'\n### {n}\n\n'+'\n'.join('- '+t(i) for i in v[k])+'\n'
b+='\n---\nDownload **WinTahoe.exe** (Windows 11, x64). WinTahoe reads the `update.json` files to update itself.\n'
print(json.dumps({'tag_name':'v'+v['version'],'target_commitish':'main','name':'WinTahoe '+v['version'],'body':b,'draft':True}))
P
)
ID=$(curl -sf -K "$H" -X POST $A/releases -d "$B" | python -c "import json,sys;print(json.load(sys.stdin)['id'])"); echo "draft $ID"
for f in WinTahoe.exe update.json update.json.sig; do
 curl -sf -K "$H" -H 'Content-Type: application/octet-stream' --data-binary @"$D/$f" "https://uploads.github.com/repos/$R/releases/$ID/assets?name=$f" | python -c "import json,sys;d=json.load(sys.stdin);print(d['name'],d['size'],d['state'],d.get('digest'))"; done
curl -sf -K "$H" -X PATCH $A/releases/$ID -d '{"draft":false,"make_latest":"true"}' | python -c "import json,sys;d=json.load(sys.stdin);print(d['html_url'],'draft',d['draft'])"
