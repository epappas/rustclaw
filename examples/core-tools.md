# Core Tools

Minimal, direct usage examples.

## HTTP Request

```
run: http_request
args: {"url":"https://example.com","method":"GET"}
```

## JSON Query

```
run: json_query
args: {"json": {"a": {"b": 1}}, "path": "$.a.b"}
```

## Workspace Search

```
run: workspace_search
args: {"pattern": "TODO", "maxResults": 10}
```

## Memory

```
run: memory_append
args: {"type": "today", "content": "Met with team."}

run: memory_read
args: {"type": "today"}

run: memory_facts_append
args: {"content": "Repository root is /root/workspace/spacejar/rustclaw."}

run: memory_facts_read

run: memory_policies_append
args: {"content": "Never delete files without explicit user approval."}

run: memory_policies_read

run: memory_soul_append
args: {"content": "Temper: calm, precise. Approach: verify before acting."}

run: memory_soul_read
```

## Time

```
run: time_now
```

## Shell & Python

```
run: bash
args: {"command": "ls -la"}

run: python
args: {"code": "print('hello')"}
```

## gRPC

```
run: grpc
args: {"target": "localhost:50051", "method": "pkg.Service/Method", "plaintext": true}
```
