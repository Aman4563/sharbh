section: Security
* `srx-llm serve` and `srx-llm chat` now write a `spend_reservations` row before each provider call and close it after. Local calls write zero-cost rows.
* Added `CMD_LLM_SPEND` (`0x0380`) so that both commands write rows through `srxd`. Both commands fail closed when the daemon cannot write the row.
* `srx-llm chat` now needs a running daemon. Run `srx daemon start` before you use it.
* The router now charges the reserved amount when a caller drops a stream after output. A repeated request id no longer causes a duplicate leg id.
