# Built-in Functions

MinInter provides a set of global functions.
To have them available on your script, you need to add them by doing
```rust
mininter::stdlib::register_stdlib(&mut vm);
```

| Function | Description |
|----------|-------------|
| `abs(n)` | Absolute value |
| `acos(n)` | Arccosine |
| `asin(n)` | Arcsine |
| `atan(y, x)` | Arctangent |
| `bitAnd(x, y)` | Binary AND between two numbers |
| `bitOr(x, y)` | Binary OR between two numbers |
| `bitXor(x, y)` | Binary XOR between two numbers |
| `ceil(n)` | Ceiling |
| `char(n)` | Character from code point |
| `code(c)` | Code point from character |
| `cos(n)` | Cosine |
| `err(s)` | Return a custom runtime error with the given text |
| `floor(n)` | Floor |
| `input(prompt)` | Read a line from stdin |
| `len(x)` | Length of string, list, or map |
| `log(n, base)` | Logarithm |
| `pi` | π constant |
| `print(x)` | Print a value to stdout |
| `range(a, b, step)` | Generate a list of numbers |
| `rnd(seed)` | Random number 0..1 (if seed is provided, first seed the rng). note: require feature "rand" |
| `round(n)` | Round to nearest |
| `sign(n)` | Sign (-1, 0, 1) |
| `sin(n)` | Sine |
| `slice(s, from, to)` | Create a slice of a String or List |
| `sqrt(n)` | Square root |
| `str(x)` | Convert to string |
| `tan(n)` | Tangent |
| `typeof(var)` | Type of variable |
| `val(x)` | Parse string to number |
