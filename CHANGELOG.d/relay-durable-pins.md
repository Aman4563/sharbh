section: Security
* Persist gateway P-256 device pins and revocation tombstones in `<state_dir>/pins/p256.json`. A restart no longer lets a changed or revoked device key pin again. The gateway refuses to start when the pin file is unreadable or corrupt.
* When all 4,096 key slots are in use, the gateway frees the slots of expired pairings.
