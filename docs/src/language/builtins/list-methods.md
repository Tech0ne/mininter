# List Methods

Methods available on all lists via the `list` prototype.

| Method | Description | Example |
|--------|-------------|---------|
| `.len` | List length | `[1,2,3].len` → `3` |
| `.push(x)` | Append element | `[1,2].push(3)` |
| `.pop` | Remove & return last | `[1,2,3].pop` → `3` |
| `.indexOf(x)` | First index of value | `[1,2,3].indexOf(2)` → `1` |
| `.sort` | Sort in place | `[3,1,2].sort` → `[1,2,3]` |
| `.join(sep)` | Join into string | `[1,2,3].join(",")` → `"1,2,3"` |
| `.hasIndex(i)` | Check index bounds | `[1,2].hasIndex(0)` → `1` |
| `.indexes` | List of indices | `[1,2,3].indexes` → `[0,1,2]` |
| `.values` | Copy of list | `[1,2].values` → `[1,2]` |
| `.remove(i)` | Remove at index | `[1,2,3].remove(1)` → `[1,3]` |
| `.insert(i, x)` | Insert at index | `[1,3].insert(1, 2)` → `[1,2,3]` |
