# Types & Values

MiniScript is dynamically typed. Every value is one of:

| Type | Example | Description |
|------|---------|-------------|
| `number` | `42`, `3.14`, `-1` | 64-bit floating point |
| `string` | `"hello"`, `"it's"` | Immutable text |
| `list` | `[1, 2, 3]` | Ordered, mutable collection |
| `map` | `{"a": 1}` | Key-value pairs, also used as objects |
| `null` | `null` | Absence of value |
| `function` | `@myFunc` | First-class callable |

Use `typeof(x)` to check a value's type at runtime:

```miniscript
print typeof(42)       // number
print typeof("hi")     // string
print typeof([1,2])    // list
print typeof({})       // map
print typeof(null)     // null
print typeof(@print)   // function
```
