# String Methods

Methods available on all strings via the `string` prototype.

| Method | Description | Example |
|--------|-------------|---------|
| `.len` | String length | `"hello".len` → `5` |
| `.upper` | Uppercase | `"hi".upper` → `"HI"` |
| `.lower` | Lowercase | `"HI".lower` → `"hi"` |
| `.indexOf(s)` | First index of substring | `"hello".indexOf("ll")` → `2` |
| `.replace(old, new)` | Replace occurrences | `"hello".replace("l", "r")` |
| `.split(sep)` | Split into list | `"a,b,c".split(",")` → `["a","b","c"]` |
| `.trim` | Remove whitespace | `" hi ".trim` → `"hi"` |
| `.hasIndex(i)` | Check index bounds | `"hi".hasIndex(0)` → `1` |
| `.code` | Code point of first char | `"A".code` → `65` |
| `.values` | List of characters | `"hi".values` → `["h","i"]` |
