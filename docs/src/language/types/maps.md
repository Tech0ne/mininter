# Maps

Maps are key-value collections. Maps also serve as objects in MiniScript's prototype-based OOP.

```miniscript
person = {}
person.name = "Alice"
person.age = 30

// Or inline
config = {"host": "localhost", "port": 8080}
```

## Access

```miniscript
m = {"x": 1, "y": 2}
print m.x          // 1
print m["y"]       // 2
```

## Map Methods

```miniscript
m = {"a": 1, "b": 2, "c": 3}
print m.hasIndex("a")   // 1 (true)
print m.len             // 3
print m.indexes         // ["a", "b", "c"]
print m.values          // [1, 2, 3]
m.remove("b")
```
