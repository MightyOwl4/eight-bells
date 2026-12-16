# eight-bells-wasm

The Eight Bells engine as WebAssembly, for the browser and for Node.

```js
import init, { judge } from "eight-bells-wasm";
await init();                      // once
const verdicts = judge(facts);     // both JSON, as in vectors/
```

Facts the engine cannot use throw an `Error`. Built and tested by
`make bindings`.
