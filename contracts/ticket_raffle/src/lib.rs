#![no_std]
use soroban_sdk::{contract, contractimpl, Address, Env, Map, Vec};

/// Raffle data stored per raffle_id:
/// (ticket_price, prize, sold_count, completed, winner)
type RaffleData = (u64, u64, u64, bool, Option<Address>);

#[contract]
pub struct TicketRaffle;

#[contractimpl]
impl TicketRaffle {
    /// Initialize the contract (admin sets up storage)
    pub fn init(env: Env) {
        if env.storage().instance().get::<_, bool>(&"initialized").is_some() {
            panic!("Already initialized");
        }
        env.storage().instance().set(&"initialized", &true);
    }

    /// Admin creates a new raffle with a given id, ticket price, and prize amount.
    pub fn create_raffle(env: Env, raffle_id: u64, ticket_price: u64, prize: u64) {
        let mut raffles: Map<u64, RaffleData> = env
            .storage()
            .instance()
            .get(&"raffles")
            .unwrap_or(Map::new(&env));

        if raffles.contains_key(raffle_id) {
            panic!("Raffle already exists");
        }

        raffles.set(raffle_id, (ticket_price, prize, 0, false, None));
        env.storage().instance().set(&"raffles", &raffles);
    }

    /// User buys a ticket for the given raffle. Records the buyer against a ticket index.
    pub fn buy_ticket(env: Env, raffle_id: u64, buyer: Address) {
        buyer.require_auth();

        let mut raffles: Map<u64, RaffleData> = env
            .storage()
            .instance()
            .get(&"raffles")
            .unwrap_or(Map::new(&env));

        let (ticket_price, prize, sold_count, completed, _winner) =
            raffles.get(raffle_id).unwrap_or((0, 0, 0, false, None));

        if completed {
            panic!("Raffle already completed");
        }

        let new_sold_count = sold_count + 1;

        raffles.set(raffle_id, (ticket_price, prize, new_sold_count, false, None));
        env.storage().instance().set(&"raffles", &raffles);

        // Map (raffle_id, ticket_index) -> buyer
        let mut ticket_holders: Map<(u64, u64), Address> = env
            .storage()
            .instance()
            .get(&"ticket_holders")
            .unwrap_or(Map::new(&env));

        ticket_holders.set((raffle_id, new_sold_count), buyer);
        env.storage().instance().set(&"ticket_holders", &ticket_holders);
    }

    /// Admin draws a winner by selecting a random ticket from the sold count.
    /// Uses simple pseudo-random selection based on environment block hash.
    pub fn draw_winner(env: Env, raffle_id: u64) -> Address {
        let mut raffles: Map<u64, RaffleData> = env
            .storage()
            .instance()
            .get(&"raffles")
            .unwrap_or(Map::new(&env));

        let (ticket_price, prize, sold_count, completed, winner) =
            raffles.get(raffle_id).unwrap_or((0, 0, 0, false, None));

        if completed {
            panic!("Raffle already completed");
        }

        if sold_count == 0 {
            panic!("No tickets sold");
        }

        // Simple pseudo-random selection using ledger data
        let rand_u64 = env.ledger().sequence() as u64
            ^ env.ledger().timestamp() as u64
            ^ raffle_id;

        let winner_index = (rand_u64 % sold_count) + 1;

        let ticket_holders: Map<(u64, u64), Address> = env
            .storage()
            .instance()
            .get(&"ticket_holders")
            .unwrap_or(Map::new(&env));

        let winning_address = ticket_holders
            .get((raffle_id, winner_index))
            .unwrap_or_else(|| panic!("Ticket holder not found"));

        raffles.set(raffle_id, (ticket_price, prize, sold_count, true, Some(winning_address.clone())));
        env.storage().instance().set(&"raffles", &raffles);

        winning_address
    }

    /// Returns (ticket_price, prize, sold_count, completed, winner) for a raffle.
    pub fn get_raffle(env: Env, raffle_id: u64) -> RaffleData {
        let raffles: Map<u64, RaffleData> = env
            .storage()
            .instance()
            .get(&"raffles")
            .unwrap_or(Map::new(&env));

        raffles.get(raffle_id).unwrap_or((0, 0, 0, false, None))
    }

    /// Returns a list of all buyer addresses for a given raffle (in ticket order).
    pub fn get_ticket_holders(env: Env, raffle_id: u64) -> Vec<Address> {
        let raffles: Map<u64, RaffleData> = env
            .storage()
            .instance()
            .get(&"raffles")
            .unwrap_or(Map::new(&env));

        let (_, _, sold_count, _, _) = raffles.get(raffle_id).unwrap_or((0, 0, 0, false, None));

        let ticket_holders: Map<(u64, u64), Address> = env
            .storage()
            .instance()
            .get(&"ticket_holders")
            .unwrap_or(Map::new(&env));

        let mut holders: Vec<Address> = Vec::new(&env);
        for i in 1..=sold_count {
            if let Some(addr) = ticket_holders.get((raffle_id, i)) {
                holders.push_back(addr);
            }
        }
        holders
    }
}
