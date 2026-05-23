#![no_std]

use soroban_sdk::{
    contract,
    contractimpl,
    contracttype,
    symbol_short,
    Env,
    String,
    Symbol,
    Vec,
};

// Wishlist item structure
#[contracttype]
#[derive(Clone, Debug)]
pub struct WishlistItem {
    id: u64,
    title: String,
    purchased: bool,
}

// Storage key
const WISHLIST_DATA: Symbol = symbol_short!("WISHLIST");

#[contract]
pub struct WishlistContract;

#[contractimpl]
impl WishlistContract {

    // Get all wishlist items
    pub fn get_wishlist(env: Env) -> Vec<WishlistItem> {

        env.storage()
            .instance()
            .get(&WISHLIST_DATA)
            .unwrap_or(Vec::new(&env))
    }

    // Create new wishlist item
    pub fn create_wishlist(
        env: Env,
        title: String
    ) -> String {

        // Get existing items
        let mut items: Vec<WishlistItem> = env.storage()
            .instance()
            .get(&WISHLIST_DATA)
            .unwrap_or(Vec::new(&env));

        // Create new item
        let item = WishlistItem {
            id: env.prng().gen::<u64>(),
            title,
            purchased: false,
        };

        // Push new item
        items.push_back(item);

        // Save back to storage
        env.storage().instance().set(&WISHLIST_DATA, &items);

        String::from_str(&env, "Wishlist item added")
    }

    // Mark item as purchased
    pub fn purchase_item(
        env: Env,
        id: u64
    ) -> String {

        let mut items: Vec<WishlistItem> = env.storage()
            .instance()
            .get(&WISHLIST_DATA)
            .unwrap_or(Vec::new(&env));

        for i in 0..items.len() {

            let mut item = items.get(i).unwrap();

            if item.id == id {

                item.purchased = true;

                items.set(i, item);

                env.storage().instance().set(&WISHLIST_DATA, &items);

                return String::from_str(&env, "Item purchased");
            }
        }

        String::from_str(&env, "Item not found")
    }

    // Delete wishlist item
    pub fn delete_item(
        env: Env,
        id: u64
    ) -> String {

        let mut items: Vec<WishlistItem> = env.storage()
            .instance()
            .get(&WISHLIST_DATA)
            .unwrap_or(Vec::new(&env));

        for i in 0..items.len() {

            if items.get(i).unwrap().id == id {

                items.remove(i);

                env.storage().instance().set(&WISHLIST_DATA, &items);

                return String::from_str(&env, "Item deleted");
            }
        }

        String::from_str(&env, "Item not found")
    }
}

mod test;