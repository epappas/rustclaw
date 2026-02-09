---
name: repo-audit
description: Audit a repo for TODO and FIXME markers.
metadata: '{"kind":"executable","goal":"Find TODO and FIXME markers in a repo","success":"Return file paths and line numbers with TODO/FIXME hits","inputs":[{"name":"path","type":"string"}],"steps":[{"tool":"exec","args":{"cmd":"rg -n \"TODO|FIXME\" {{path}}"}}],"requires":{"bins":["rg"]}}'
---

# Repo Audit

This skill searches a repo for TODO and FIXME markers.
