# eight-bells, for Python

The Eight Bells engine as an extension module: one wheel for
Python 3.11 and later.

```python
import eight_bells
verdicts = eight_bells.judge(facts)   # both JSON, as in vectors/
```

Facts the engine cannot use raise `ValueError`. Built and tested by
`make bindings`.
