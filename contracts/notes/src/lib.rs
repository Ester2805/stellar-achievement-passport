#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short,
    Address, Env, String, Symbol, Vec,
};

#[contracttype]
#[derive(Clone, Debug)]
pub struct Achievement {
    id: u64,
    owner: Address,
    skill_name: String,
    category: String,
    level: String,
    description: String,
    verified: bool,
    created_at: u64,
}

const ACHIEVEMENT_DATA: Symbol = symbol_short!("ACHIEVE");

#[contract]
pub struct AchievementPassportContract;

#[contractimpl]
impl AchievementPassportContract {
    pub fn get_achievements(env: Env) -> Vec<Achievement> {
        env.storage()
            .instance()
            .get(&ACHIEVEMENT_DATA)
            .unwrap_or(Vec::new(&env))
    }

    pub fn create_achievement(
        env: Env,
        owner: Address,
        skill_name: String,
        category: String,
        level: String,
        description: String,
    ) -> String {
        owner.require_auth();

        let mut achievements: Vec<Achievement> = env
            .storage()
            .instance()
            .get(&ACHIEVEMENT_DATA)
            .unwrap_or(Vec::new(&env));

        let achievement = Achievement {
            id: env.prng().gen::<u64>(),
            owner,
            skill_name,
            category,
            level,
            description,
            verified: false,
            created_at: env.ledger().timestamp(),
        };

        achievements.push_back(achievement);

        env.storage()
            .instance()
            .set(&ACHIEVEMENT_DATA, &achievements);

        String::from_str(&env, "Achievement successfully created")
    }

    pub fn get_achievements_by_owner(env: Env, owner: Address) -> Vec<Achievement> {
        let achievements: Vec<Achievement> = env
            .storage()
            .instance()
            .get(&ACHIEVEMENT_DATA)
            .unwrap_or(Vec::new(&env));

        let mut result = Vec::new(&env);

        for i in 0..achievements.len() {
            let achievement = achievements.get(i).unwrap();

            if achievement.owner == owner {
                result.push_back(achievement);
            }
        }

        result
    }

    pub fn verify_achievement(env: Env, id: u64) -> String {
        let mut achievements: Vec<Achievement> = env
            .storage()
            .instance()
            .get(&ACHIEVEMENT_DATA)
            .unwrap_or(Vec::new(&env));

        for i in 0..achievements.len() {
            let mut achievement = achievements.get(i).unwrap();

            if achievement.id == id {
                achievement.verified = true;
                achievements.set(i, achievement);

                env.storage()
                    .instance()
                    .set(&ACHIEVEMENT_DATA, &achievements);

                return String::from_str(&env, "Achievement successfully verified");
            }
        }

        String::from_str(&env, "Achievement not found")
    }

    pub fn delete_achievement(env: Env, id: u64) -> String {
        let mut achievements: Vec<Achievement> = env
            .storage()
            .instance()
            .get(&ACHIEVEMENT_DATA)
            .unwrap_or(Vec::new(&env));

        for i in 0..achievements.len() {
            if achievements.get(i).unwrap().id == id {
                achievements.remove(i);

                env.storage()
                    .instance()
                    .set(&ACHIEVEMENT_DATA, &achievements);

                return String::from_str(&env, "Achievement successfully deleted");
            }
        }

        String::from_str(&env, "Achievement not found")
    }
}

mod test;