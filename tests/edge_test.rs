use rlpenc::rlp::{parse, to_hex, Item};

#[test]
fn nested_empty_list_stays_empty() {
    let encoded = parse("[[]]").expect("input should parse").encode();
    assert_eq!(to_hex(&encoded), "0xc1c0");
}

#[test]
fn list_longer_than_55_bytes_gets_long_prefix() {
    let items: Vec<Item> = (0..60).map(|_| Item::Bytes(vec![0x01])).collect();
    let encoded = Item::List(items).encode();
    assert_eq!(encoded[0], 0xf8);
    assert_eq!(encoded[1], 60);
}
