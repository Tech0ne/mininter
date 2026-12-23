# for

Iterates over a list or range.

```miniscript
// Over a list
for item in [1, 2, 3]
    print item
end for

// Over a range
for i in range(5)
    print i    // 0, 1, 2, 3, 4
end for

// Over a range with step
for i in range(0, 10, 2)
    print i    // 0, 2, 4, 6, 8
end for

// Over map keys
m = {"a": 1, "b": 2}
for key in m.indexes
    print key + ": " + m[key]
end for
```
