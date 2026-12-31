section: Fixed
* Stop `llama-server` when `srxd` stops, also after a kill of `srxd`. Before, the server continued to run and held its memory. On macOS and Linux, a small guard process does this work.
* On macOS, `srxd` now needs `srx-jail` to start `llama-server`. All release packages contain `srx-jail`.
