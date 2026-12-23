# OOP & Prototypes

MiniScript uses prototype-based object-oriented programming. There are no classes — objects are maps, and inheritance is achieved through the `__isa` chain. An helper to the `__isa` chain is the `new` keyword.

```miniscript
Shape = {}
Shape.sides = 0

Square = new Shape

print Square.sides // 0

Square.sides = 4

print Square.sides // 4
print Square isa Shape // 1

object = new Square

print object.sides // 4
print object isa Square // 1
print object isa Shape // 1
```
