#!/usr/bin/env bash
# Publishes a release prepared by scripts/make-release.ps1. PUBLIC: every installed WinTahoe offers it.
#   bash scripts/publish-release.sh 1.1 target/publication/v1.1
# It goes to WinTahoe (the installer, for people) and then to WinTahoe_Update (with the files the updater reads). A repository
# that has this version already is left alone. The GitHub login comes from git's credential manager and is never printed.
set -eo pipefail
V=$1; D=$2; API=https://api.github.com/repos/Valxor
T=$(printf 'protocol=https\nhost=github.com\n\n' | git credential fill 2>/dev/null | sed -n 's/^password=//p')
H=$(mktemp); printf 'header = "Authorization: Bearer %s"\n' "$T" > "$H"; trap 'rm -f "$H"' EXIT; unset T

notes() { python -X utf8 - "$V" "$D/update.json" "$1" <<'P'
import json,sys
v=next(x for x in json.load(open(sys.argv[2],encoding='utf-8'))['changelog'] if x['version']==sys.argv[1])
t=lambda x: x if isinstance(x,str) else x['en']
main=sys.argv[3]=='WinTahoe'
b='![WinTahoe](https://raw.githubusercontent.com/Valxor/WinTahoe/main/assets/readme/banner.png)\n\n' if main else ''
b+=t(v.get('title',''))+'\n'
for k,n in (('new','New'),('improved','Improved'),('fixed','Fixed')):
    if v.get(k): b+=f'\n### {n}\n\n'+'\n'.join('- '+t(i) for i in v[k])+'\n'
if main:
    b+='\n### Install\n\n1. Download **WinTahoe.exe** below (Windows 11, x64).\n2. Open it and accept the administrator prompt. The program is not signed: Windows SmartScreen may warn the first time.\n3. Choose **Full** or **Minimal**.\n\nAlready on WinTahoe? Open the logo menu and choose the WinTahoe update.\n'
else:
    b+='\n---\nDownload **WinTahoe.exe** (Windows 11, x64). WinTahoe reads the `update.json` files to update itself.\n'
print(json.dumps({'tag_name':'v'+v['version'],'target_commitish':'main','name':'WinTahoe '+v['version'],'body':b,'draft':True}))
P
}

release() { # repository, files...
    local r=$1 id b f; shift
    if curl -sf -o /dev/null -K "$H" "$API/$r/releases/tags/v$V"; then echo "$r: v$V is already there"; return; fi
    b=$(notes "$r")
    id=$(curl -sf -K "$H" -X POST "$API/$r/releases" -d "$b" | python -c "import json,sys;print(json.load(sys.stdin)['id'])"); echo "$r: draft $id"
    for f in "$@"; do
        curl -sf -K "$H" -H 'Content-Type: application/octet-stream' --data-binary @"$D/$f" "https://uploads.github.com/repos/Valxor/$r/releases/$id/assets?name=$f" | python -c "import json,sys;d=json.load(sys.stdin);print(d['name'],d['size'],d['state'],d.get('digest'))"
    done
    curl -sf -K "$H" -X PATCH "$API/$r/releases/$id" -d '{"draft":false,"make_latest":"true"}' | python -c "import json,sys;d=json.load(sys.stdin);print(d['html_url'],'draft',d['draft'])"
}

release WinTahoe WinTahoe.exe
release WinTahoe_Update WinTahoe.exe update.json update.json.sig
