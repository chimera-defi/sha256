//! Public-API length contract: the batch wrappers panic on mismatched slice
//! lengths on every backend, not only the ones that check it themselves.

use tape_sha256::hash_many;

#[test]
#[should_panic]
fn hash_many_panics_when_out_is_longer_than_input() {
    let msgs: [&[u8]; 1] = [b"abc"];
    let mut out = [[0u8; 32]; 2];
    hash_many(&msgs, &mut out);
}
