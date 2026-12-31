#!/bin/bash
# status.sh SINCE: runs, workflows, worktrees, disk
P=/root/.claude/projects/-home-user/bd5ef89e-7e5f-5d80-b6eb-89b55275d9a4/subagents/workflows; date -u
gh api "repos/ctadros1/The-Civilization-Engine/actions/runs?per_page=24" --jq ".workflow_runs[]|select(.status!=\"completed\" or .updated_at>\"$1\")|\"\(.id) \(.head_branch) \(.path[18:]) \(.status) \(.conclusion) \(.updated_at)\""
for d in wf_fb752b49-a00 wf_e8f9233c-bb1 wf_eb27f806-2a6 wf_083aadb9-201 wf_48a6d223-3db wf_136e8782-c64 wf_43c4855f-611 wf_f65f788b-976; do python3 -I - $P/$d <<'E'
import json,sys,os,time
D=sys.argv[1]; L={};R=set()
for l in open(D+'/journal.jsonl'):
    d=json.loads(l)
    if d['type']=='started': L[d['agentId']]=d.get('label')
    if d['type']=='result': R.add(d['agentId'])
for a,b in L.items():
    f=f'{D}/agent-{a}.jsonl'
    t=time.strftime('%H:%M',time.gmtime(os.path.getmtime(f))) if os.path.exists(f) else '-'
    print(D[-15:],'DONE' if a in R else 'busy',b,a,t)
E
done
W=/home/user/The-Civilization-Engine/.claude/worktrees; for w in b29a b11a laws1 fieldledger millsurvey l05a halls harvestcarts doorsteps knownrows ground millweigh; do echo "$w $(git -C $W/$w branch --show-current) dirty=$(git -C $W/$w status --short | wc -l) $(git -C $W/$w log --oneline -1 | cut -c1-90) t=$(du -sm $W/$w/kernel/target 2>/dev/null | cut -f1)"; done; df -h /home/user | tail -1; uptime; pgrep -xc cargo
