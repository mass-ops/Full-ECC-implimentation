# ECC Hybrid Encryption in Rust

A from-scratch implementation of Elliptic Curve Diffie-Hellman (ECDH) key exchange paired with hash-based key derivation and XOR stream encryption in Rust.

## How It Works

Instead of encrypting data directly with curve math, this project uses a hybrid approach:

1. **Curve Setup:** Defines a finite-field elliptic curve `y^2 = x^3 + 2x + 3 (mod 97)` and a shared public generator point `G = (3, 6)`.
2. **Key Generation:** Alice and Bob each generate a random private key (`kalice`, `kbob`) and multiply it by `G` to get their public keys.
3. **Shared Secret (ECDH):** Alice multiplies Bob's public key by her private key, and Bob multiplies Alice's public key by his private key. Both arrive at the exact same shared point `(x, y)`.
4. **Key Derivation:** The shared point's `x`-coordinate and the round index are passed into a hasher to produce a unique encryption key for each symbol.
5. **Encryption & Decryption:** Plaintext numbers are encrypted using bitwise XOR (`^`) with the hashed key, and decrypted by running XOR a second time.

## Running the Project

Make sure you have Rust installed along with the `rand` and `num-bigint` crates, then run:

```bash
cargo run --release
```

## Sample Output

```text
this is alice pub key:Coordinate(80, 87)
this bob pub key:Coordinate(80, 87)
shared keys:Coordinate(3, 91),Coordinate(3, 91)
this the clear text before encryption : 55
the hash for this round is : 13104567801733872462
the encrypted symbol : 13104567801733872505
the decrypted symbol : 55
***************
this the clear text before encryption : 66
the hash for this round is : 13029567092608895921
the encrypted symbol : 13029567092608895987
the decrypted symbol : 66
***************
this the clear text before encryption : 32
the hash for this round is : 6375261556714625017
the encrypted symbol : 6375261556714624985
the decrypted symbol : 32
***************
this the clear text before encryption : 543
the hash for this round is : 3238276045660894233
the encrypted symbol : 3238276045660894726
the decrypted symbol : 543
***************
this the clear text before encryption : 756
the hash for this round is : 8852890206570031074
the encrypted symbol : 8852890206570030358
the decrypted symbol : 756
***************
```

## Notes

* **Educational Parameters:** Uses a small prime (`p = 97`) so points can be checked easily. Real-world ECC uses 256-bit primes (like `secp256k1` or `Curve25519`) and ciphers like `AES-GCM`.
* **Point at Infinity:** If a random private key hits a multiple of the generator's subgroup order, the shared point becomes `Identity` and should be regenerated.