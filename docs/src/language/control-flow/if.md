# if / else if / else

```miniscript
x = 42

if x > 100 then
    print "big"
else if x > 10 then
    print "medium"
else
    print "small"
end if
```

Single-line form:

```miniscript
if x > 0 then print "positive"
```

## Truthiness

- `0`, `""`, `null`, `[]` are falsy
- Everything else is truthy
