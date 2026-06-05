#![no_std]

use soroban_sdk::{contract, contractevent, contractimpl, contracttype, Address, BytesN, Env, String};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SellerProfile {
    pub seller: Address,
    pub business_hash: BytesN<32>,
    pub reputation_score: u32,
    pub dispute_count: u32,
    pub status: u32,
    pub verified_ledger: u32,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OrderEscrow {
    pub buyer: Address,
    pub seller: Address,
    pub evidence_hash: BytesN<32>,
    pub amount: i128,
    pub status: u32,
    pub opened_ledger: u32,
}

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Admin,
    Seller(Address),
    Order(BytesN<32>),
}

#[contractevent(topics = ["seller_verified"])]
pub struct SellerVerified {
    pub seller: Address,
    pub score: u32,
}

#[contractevent(topics = ["order_status"])]
pub struct OrderStatus {
    pub order_id: BytesN<32>,
    pub status: u32,
}

#[contract]
pub struct SellerIdentityEscrow;

#[contractimpl]
impl SellerIdentityEscrow {
    pub fn __constructor(env: Env, admin: Address) {
        env.storage().instance().set(&DataKey::Admin, &admin);
    }

    pub fn verify_seller(env: Env, seller: Address, business_hash: BytesN<32>, reputation_score: u32) -> SellerProfile {
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        admin.require_auth();
        let profile = SellerProfile {
            seller: seller.clone(),
            business_hash,
            reputation_score,
            dispute_count: 0,
            status: 1,
            verified_ledger: env.ledger().sequence(),
        };
        env.storage().persistent().set(&DataKey::Seller(seller.clone()), &profile);
        SellerVerified { seller, score: reputation_score }.publish(&env);
        profile
    }

    pub fn open_order(
        env: Env,
        buyer: Address,
        seller: Address,
        order_id: BytesN<32>,
        evidence_hash: BytesN<32>,
        amount: i128,
    ) -> OrderEscrow {
        buyer.require_auth();
        let profile: SellerProfile = env.storage().persistent().get(&DataKey::Seller(seller.clone())).unwrap();
        if profile.status != 1 {
            panic!("seller not verified");
        }
        let order = OrderEscrow {
            buyer,
            seller,
            evidence_hash,
            amount,
            status: 1,
            opened_ledger: env.ledger().sequence(),
        };
        env.storage().persistent().set(&DataKey::Order(order_id.clone()), &order);
        OrderStatus { order_id, status: 1 }.publish(&env);
        order
    }

    pub fn release_order(env: Env, order_id: BytesN<32>, buyer: Address) -> OrderEscrow {
        buyer.require_auth();
        let mut order: OrderEscrow = env.storage().persistent().get(&DataKey::Order(order_id.clone())).unwrap();
        if order.buyer != buyer {
            panic!("buyer mismatch");
        }
        order.status = 2;
        env.storage().persistent().set(&DataKey::Order(order_id.clone()), &order);
        OrderStatus { order_id, status: 2 }.publish(&env);
        order
    }

    pub fn flag_seller(env: Env, seller: Address, status: u32) -> SellerProfile {
        let admin: Address = env.storage().instance().get(&DataKey::Admin).unwrap();
        admin.require_auth();
        let mut profile: SellerProfile = env.storage().persistent().get(&DataKey::Seller(seller.clone())).unwrap();
        profile.status = status;
        profile.dispute_count += 1;
        env.storage().persistent().set(&DataKey::Seller(seller), &profile);
        profile
    }

    pub fn get_seller(env: Env, seller: Address) -> Option<SellerProfile> {
        env.storage().persistent().get(&DataKey::Seller(seller))
    }

    pub fn get_order(env: Env, order_id: BytesN<32>) -> Option<OrderEscrow> {
        env.storage().persistent().get(&DataKey::Order(order_id))
    }

    pub fn risk_api_label(env: Env) -> String {
        String::from_str(&env, "MarketTrust EscrowID")
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::{testutils::Address as _, Env};

    #[test]
    fn verifies_seller_and_releases_order() {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::generate(&env);
        let seller = Address::generate(&env);
        let buyer = Address::generate(&env);
        let contract_id = env.register(SellerIdentityEscrow, (&admin,));
        let client = SellerIdentityEscrowClient::new(&env, &contract_id);
        client.verify_seller(&seller, &BytesN::from_array(&env, &[1; 32]), &94);
        let order_id = BytesN::from_array(&env, &[2; 32]);
        client.open_order(&buyer, &seller, &order_id, &BytesN::from_array(&env, &[3; 32]), &2500000);
        let order = client.release_order(&order_id, &buyer);
        assert_eq!(order.status, 2);
    }
}
