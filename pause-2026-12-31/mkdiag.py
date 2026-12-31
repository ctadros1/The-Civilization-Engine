# usage: mkdiag.py <template> <out> <script-file> : puts a script in the long job's run step
import sys
s=open(sys.argv[1]).read(); body=open(sys.argv[3]).read()
a=s.index('          # Diagnostic (scratch, never merged)'); b=s.index('          for f in "$RUNNER_TEMP"/arc/*.txt; do',a)
s=s[:a]+''.join(('          '+l if l.strip() else l) for l in body.splitlines(True))+s[b:]
open(sys.argv[2],'w').write(s)
