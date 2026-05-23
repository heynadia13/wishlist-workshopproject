#![cfg(test)]

use super::*;
use soroban_sdk::{Env, String};

#[test]
fn test_create_wishlist() {

    // Create test environment
    let env = Env::default();

    // Register contract
    let contract_id = env.register(WishlistContract, ());

    // Create contract client
    let client = WishlistContractClient::new(&env, &contract_id);

    // Call create_wishlist function
    let result = client.create_wishlist(
        &String::from_str(&env, "Gaming Laptop")
    );

    // Validate result message
    assert_eq!(
        result,
        String::from_str(&env, "Wishlist item added")
    );

    // Get wishlist items
    let items = client.get_wishlist();

    // Ensure item count is 1
    assert_eq!(items.len(), 1);
}

#[test]
fn test_delete_item() {

    let env = Env::default();

    let contract_id = env.register(WishlistContract, ());

    let client = WishlistContractClient::new(&env, &contract_id);

    // Create item
    client.create_wishlist(
        &String::from_str(&env, "iPhone 15")
    );

    // Get all items
    let items = client.get_wishlist();

    // Get first item ID
    let first_item = items.get(0).unwrap();

    // Delete item
    let result = client.delete_item(&first_item.id);

    // Validate delete message
    assert_eq!(
        result,
        String::from_str(&env, "Item deleted")
    );
}

#[test]
fn test_purchase_item() {

    let env = Env::default();

    let contract_id = env.register(WishlistContract, ());

    let client = WishlistContractClient::new(&env, &contract_id);

    // Create item
    client.create_wishlist(
        &String::from_str(&env, "PlayStation 5")
    );

    // Get items
    let items = client.get_wishlist();

    // Get first item
    let first_item = items.get(0).unwrap();

    // Purchase item
    let result = client.purchase_item(&first_item.id);

    // Validate result
    assert_eq!(
        result,
        String::from_str(&env, "Item purchased")
    );
}