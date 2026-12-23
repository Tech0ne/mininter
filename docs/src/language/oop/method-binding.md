# Method Binding

When accessing a callable property via dot notation, MiniScript-RS creates a **BoundMethod** that remembers both the function and the object (`self`):

```miniscript
Animal = {}
Animal.speak = function
    print self.sound
end function

dog = new Animal
dog.sound = "Woof!"

// dog.speak creates a BoundMethod: {func: speak, self: dog}
dog.speak   // self.sound resolves to "Woof!"
```

This ensures `self` always refers to the object the method was accessed on, even if the function is stored elsewhere in the prototype chain.
