### `Context` based architecture.
> Offers the [`ContextProvider`](./provider.rs) *struct* for handling context shares and storage.
> Each part can ask for a chunk of the context by asking the [`ContextProvider`](./provider.rs) *instance* by its `get_context_*()` with the `*` being either `component`, `controller`, or something else.

### **_Exports the following:_**
> [`ContextProvider`](./provider.rs) *struct*