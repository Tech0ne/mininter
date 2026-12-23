# Prototype Chains

Prototypes can be chained for multi-level inheritance:

```miniscript
Shape = {}
Shape.sides = 0
Shape.describe = function
    print "A shape with " + self.sides + " sides"
end function

Polygon = new Shape

Triangle = new Polygon
Triangle.sides = 3

Square = new Polygon
Square.sides = 4

Square.describe   // A shape with 4 sides

print Square isa Polygon   // 1 (true)
print Square isa Shape     // 1 (true)
```

## Built-in Prototypes

Strings, lists, and maps have built-in prototypes that provide their methods. These are accessible as globals:

```miniscript
// These are the prototype maps:
// string — methods like .len, .upper, .lower, .split, etc.
// list   — methods like .push, .pop, .sort, .indexOf, etc.
// map    — methods like .hasIndex, .remove, .indexes, etc.
```
