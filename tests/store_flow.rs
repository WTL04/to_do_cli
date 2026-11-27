// Integration-style test that includes backend.rs directly,
// since this is a binary crate with no lib.rs.
#[path = "../src/backend.rs"]
mod backend;

use backend::Store;

#[test]
fn load_add_delete_flow() {
    // TEST: testing load + add + delete
    let mut store = Store::default();
    let test_list = "11/16/2026 TODO";

    store.create_list(test_list.to_string()).unwrap();
    store.add_to_list(test_list, "walk the dog").unwrap();
    store.add_to_list(test_list, "do laundry").unwrap();
    store.add_to_list(test_list, "do homework").unwrap();
    store.add_to_list(test_list, "wash the dishes").unwrap();

    let lists = store.view_my_lists().unwrap();
    assert!(lists.contains(&test_list.to_string()));

    let items = store.view_items_in_list(test_list).unwrap();
    assert_eq!(items.len(), 4);

    store.delete_from_list(test_list, 0).unwrap();
    store.delete_from_list(test_list, 0).unwrap();
    store.delete_from_list(test_list, 0).unwrap();
    store.delete_from_list(test_list, 0).unwrap();

    // list is now empty: viewing and deleting should error
    assert!(store.view_items_in_list(test_list).is_err());
    assert!(store.delete_from_list(test_list, 0).is_err()); // should throw error
}

#[test]
fn delete_list_flow() {
    let mut store = Store::default();
    let test_list = "delete-me";

    // deleting a non-existing list errors
    assert!(store.delete_list(test_list).is_err());

    // deleting an existing list succeeds
    store.create_list(test_list.to_string()).unwrap();
    assert!(store.delete_list(test_list).is_ok());

    // deleting it again errors since it is gone
    assert!(store.delete_list(test_list).is_err());
}
