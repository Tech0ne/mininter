# new & __isa

`new` creates a new map with `__isa` pointing to the prototype:

```miniscript
Animal = {}
Animal.sound = "..."
Animal.speak = function
    print self.sound
end function

dog = new Animal
dog.sound = "Woof!"
dog.speak        // Woof!

print dog isa Animal   // 1 (true)
```

The new object inherits all properties and methods from the prototype. Setting a property on the child does not affect the parent.

## How `new` Works

`new Animal` is equivalent to:

```miniscript
dog = {}
dog.__isa = Animal
```

Property lookup walks the `__isa` chain: if `dog.speak` isn't found on `dog`, it checks `dog.__isa` (Animal), then `Animal.__isa`, etc.
