section: Fixed

* Stop `srx-webview`, `srx-proxy`, and `srx-mesh` workers when `srxd` exits, also after `SIGKILL` (#1714).
* Remove a refused browser worker socket, so that the next `srxd` can start a new worker.
* Kill the test daemon in CLI tests that end early.
