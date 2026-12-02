### `Lifecycle` Flow.
The program is split into three stages:
1. `initialization`: prepares resources, attaches components and controllers to contextes, allocates memory, and pre-generates some [**_stuff_**](/docs/pre-generated.md).
2. `runtime`: API for it is [`begin`](./begin.rs), is the main game loop and is where you can actually play that game, the runtime is split into 2 types of updates:  
          - `render`: Which handles rendering and displaying stuff while also updating interpolation pools. Also checks input at this stage.  
          - `update`: heavy part of the game, does hot reloading, mesh building, physics, and allot of more and more heavy calculation or allocation.
3. `cleanup`: Finaly, the last stage that cleans everything that the two stages had made a mess out of.