section: Fixed
* Stop the gateway daemon event reader when the `serve_gateway` future is dropped. The blocking reader stayed connected and blocked runtime shutdown.
