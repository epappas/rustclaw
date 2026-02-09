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
