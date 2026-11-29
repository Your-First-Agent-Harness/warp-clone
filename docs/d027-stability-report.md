# D027 warp-clone stability report

- Session profile: deterministic offline mock agent session
- Agent rounds: 15
- Commands executed: 15/15 approved
- Blocks recorded: 45 (agent, command, output per round)
- Ledger entries: 15
- First ledger step: 0
- Last ledger step: 14
- Final block ID: 44 (next ID: 45)
- Network/provider dependency: none
- Result: PASS

The soak test uses a fixed command sequence (`printf round-00` through
`printf round-14`) and a mock runner. It asserts command order, approval
ledger cardinality and decisions, block cardinality, and contiguous IDs.
