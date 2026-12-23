# Map Methods

Methods available on all maps via the `map` prototype.

| Method | Description | Example |
|--------|-------------|---------|
| `.len` | Number of keys | `{"a":1}.len` → `1` |
| `.hasIndex(k)` | Check if key exists | `{"a":1}.hasIndex("a")` → `1` |
| `.indexes` | List of keys | `{"a":1,"b":2}.indexes` → `["a","b"]` |
| `.values` | List of values | `{"a":1,"b":2}.values` → `[1,2]` |
| `.remove(k)` | Remove a key | `m.remove("key")` |
