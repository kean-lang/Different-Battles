### Component Based Arhitecture.
> Components are part of the games system that offers handles and activates or creates actions. The [`InputListener`](./input.rs) *struct* is a system component that handles inputs and activates actions based on the input being handled, and the handles that [`InputListener`](./input.rs) sends are enumerated by the [`InputAction`](./input.rs) *enum* that carries all the possible varient of an action being activated.   
> The `macroquad::input::KeyCode` or `KeyCode` *(when used)* is a key for whatever the action is binded to.

### **_Exports the following:_**
> - [`InputListener`](./input.rs) *struct*  
> - [`InputAction`](./input.rs) *enum*  