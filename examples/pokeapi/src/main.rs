//! Compile the full PokéAPI router with a stub for every handler.

pub mod poke_api_api;

use axum::extract::State;
use axum::http::StatusCode;
use poke_api_api::{PokeApiApi, types};

struct Stub;

impl PokeApiApi for Stub {
    type State = ();

    /// Get API metadata
    ///
    /// Returns metadata about the current deployed version of the API, including the git commit hash, deploy date, and tag (if any).
    async fn meta_retrieve(
        _state: State<Self::State>,
    ) -> Result<types::PokeapiMetaResponse, StatusCode> {
        unimplemented!()
    }

    /// List abilities
    ///
    /// Abilities provide passive effects for Pokémon in battle or in the overworld. Pokémon have multiple possible abilities but can have only one ability at a time. Check out [Bulbapedia](http://bulbapedia.bulbagarden.net/wiki/Ability) for greater detail.
    async fn ability_list(
        _state: State<Self::State>,
        _query: types::AbilityListQuery,
    ) -> Result<types::PaginatedAbilitySummaryList, StatusCode> {
        unimplemented!()
    }

    /// Get ability
    ///
    /// Abilities provide passive effects for Pokémon in battle or in the overworld. Pokémon have multiple possible abilities but can have only one ability at a time. Check out [Bulbapedia](http://bulbapedia.bulbagarden.net/wiki/Ability) for greater detail.
    async fn ability_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::AbilityDetail, StatusCode> {
        unimplemented!()
    }

    /// List berries
    ///
    /// Berries are small fruits that can provide HP and status condition restoration, stat enhancement, and even damage negation when eaten by Pokémon. Check out [Bulbapedia](http://bulbapedia.bulbagarden.net/wiki/Berry) for greater detail.
    async fn berry_list(
        _state: State<Self::State>,
        _query: types::BerryListQuery,
    ) -> Result<types::PaginatedBerrySummaryList, StatusCode> {
        unimplemented!()
    }

    /// Get a berry
    ///
    /// Berries are small fruits that can provide HP and status condition restoration, stat enhancement, and even damage negation when eaten by Pokémon. Check out [Bulbapedia](http://bulbapedia.bulbagarden.net/wiki/Berry) for greater detail.
    async fn berry_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::BerryDetail, StatusCode> {
        unimplemented!()
    }

    /// List berry firmness
    ///
    /// Berries can be soft or hard. Check out [Bulbapedia](http://bulbapedia.bulbagarden.net/wiki/Category:Berries_by_firmness) for greater detail.
    async fn berry_firmness_list(
        _state: State<Self::State>,
        _query: types::BerryFirmnessListQuery,
    ) -> Result<types::PaginatedBerryFirmnessSummaryList, StatusCode> {
        unimplemented!()
    }

    /// Get berry by firmness
    ///
    /// Berries can be soft or hard. Check out [Bulbapedia](http://bulbapedia.bulbagarden.net/wiki/Category:Berries_by_firmness) for greater detail.
    async fn berry_firmness_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::BerryFirmnessDetail, StatusCode> {
        unimplemented!()
    }

    /// List berry flavors
    ///
    /// Flavors determine whether a Pokémon will benefit or suffer from eating a berry based on their **nature**. Check out [Bulbapedia](http://bulbapedia.bulbagarden.net/wiki/Flavor) for greater detail.
    async fn berry_flavor_list(
        _state: State<Self::State>,
        _query: types::BerryFlavorListQuery,
    ) -> Result<types::PaginatedBerryFlavorSummaryList, StatusCode> {
        unimplemented!()
    }

    /// Get berries by flavor
    ///
    /// Flavors determine whether a Pokémon will benefit or suffer from eating a berry based on their **nature**. Check out [Bulbapedia](http://bulbapedia.bulbagarden.net/wiki/Flavor) for greater detail.
    async fn berry_flavor_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::BerryFlavorDetail, StatusCode> {
        unimplemented!()
    }

    /// List characteristics
    ///
    /// Characteristics indicate which stat contains a Pokémon's highest IV. A Pokémon's Characteristic is determined by the remainder of its highest IV divided by 5 (gene_modulo). Check out [Bulbapedia](http://bulbapedia.bulbagarden.net/wiki/Characteristic) for greater detail.
    async fn characteristic_list(
        _state: State<Self::State>,
        _query: types::CharacteristicListQuery,
    ) -> Result<types::PaginatedCharacteristicSummaryList, StatusCode> {
        unimplemented!()
    }

    /// Get characteristic
    ///
    /// Characteristics indicate which stat contains a Pokémon's highest IV. A Pokémon's Characteristic is determined by the remainder of its highest IV divided by 5 (gene_modulo). Check out [Bulbapedia](http://bulbapedia.bulbagarden.net/wiki/Characteristic) for greater detail.
    async fn characteristic_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::CharacteristicDetail, StatusCode> {
        unimplemented!()
    }

    /// List contest types
    ///
    /// Contest types are categories judges used to weigh a Pokémon's condition in Pokémon contests. Check out [Bulbapedia](http://bulbapedia.bulbagarden.net/wiki/Contest_condition) for greater detail.
    async fn contest_type_list(
        _state: State<Self::State>,
        _query: types::ContestTypeListQuery,
    ) -> Result<types::PaginatedContestTypeSummaryList, StatusCode> {
        unimplemented!()
    }

    /// Get contest type
    ///
    /// Contest types are categories judges used to weigh a Pokémon's condition in Pokémon contests. Check out [Bulbapedia](http://bulbapedia.bulbagarden.net/wiki/Contest_condition) for greater detail.
    async fn contest_type_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::ContestTypeDetail, StatusCode> {
        unimplemented!()
    }

    /// List contest effects
    ///
    /// Contest effects refer to the effects of moves when used in contests.
    async fn contest_effect_list(
        _state: State<Self::State>,
        _query: types::ContestEffectListQuery,
    ) -> Result<types::PaginatedContestEffectSummaryList, StatusCode> {
        unimplemented!()
    }

    /// Get contest effect
    ///
    /// Contest effects refer to the effects of moves when used in contests.
    async fn contest_effect_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::ContestEffectDetail, StatusCode> {
        unimplemented!()
    }

    /// List egg groups
    ///
    /// Egg Groups are categories which determine which Pokémon are able to interbreed. Pokémon may belong to either one or two Egg Groups. Check out [Bulbapedia](http://bulbapedia.bulbagarden.net/wiki/Egg_Group) for greater detail.
    async fn egg_group_list(
        _state: State<Self::State>,
        _query: types::EggGroupListQuery,
    ) -> Result<types::PaginatedEggGroupSummaryList, StatusCode> {
        unimplemented!()
    }

    /// Get egg group
    ///
    /// Egg Groups are categories which determine which Pokémon are able to interbreed. Pokémon may belong to either one or two Egg Groups. Check out [Bulbapedia](http://bulbapedia.bulbagarden.net/wiki/Egg_Group) for greater detail.
    async fn egg_group_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::EggGroupDetail, StatusCode> {
        unimplemented!()
    }

    /// List encounter methods
    ///
    /// Methods by which the player might can encounter Pokémon in the wild, e.g., walking in tall grass. Check out Bulbapedia for greater detail.
    async fn encounter_method_list(
        _state: State<Self::State>,
        _query: types::EncounterMethodListQuery,
    ) -> Result<types::PaginatedEncounterMethodSummaryList, StatusCode> {
        unimplemented!()
    }

    /// Get encounter method
    ///
    /// Methods by which the player might can encounter Pokémon in the wild, e.g., walking in tall grass. Check out Bulbapedia for greater detail.
    async fn encounter_method_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::EncounterMethodDetail, StatusCode> {
        unimplemented!()
    }

    /// List encounter conditions
    ///
    /// Conditions which affect what pokemon might appear in the wild, e.g., day or night.
    async fn encounter_condition_list(
        _state: State<Self::State>,
        _query: types::EncounterConditionListQuery,
    ) -> Result<types::PaginatedEncounterConditionSummaryList, StatusCode> {
        unimplemented!()
    }

    /// Get encounter condition
    ///
    /// Conditions which affect what pokemon might appear in the wild, e.g., day or night.
    async fn encounter_condition_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::EncounterConditionDetail, StatusCode> {
        unimplemented!()
    }

    /// List encounter condition values
    ///
    /// Encounter condition values are the various states that an encounter condition can have, i.e., time of day can be either day or night.
    async fn encounter_condition_value_list(
        _state: State<Self::State>,
        _query: types::EncounterConditionValueListQuery,
    ) -> Result<types::PaginatedEncounterConditionValueSummaryList, StatusCode> {
        unimplemented!()
    }

    /// Get encounter condition value
    ///
    /// Encounter condition values are the various states that an encounter condition can have, i.e., time of day can be either day or night.
    async fn encounter_condition_value_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::EncounterConditionValueDetail, StatusCode> {
        unimplemented!()
    }

    /// List evolution chains
    ///
    /// Evolution chains are essentially family trees. They start with the lowest stage within a family and detail evolution conditions for each as well as Pokémon they can evolve into up through the hierarchy.
    async fn evolution_chain_list(
        _state: State<Self::State>,
        _query: types::EvolutionChainListQuery,
    ) -> Result<types::PaginatedEvolutionChainSummaryList, StatusCode> {
        unimplemented!()
    }

    /// Get evolution chain
    ///
    /// Evolution chains are essentially family trees. They start with the lowest stage within a family and detail evolution conditions for each as well as Pokémon they can evolve into up through the hierarchy.
    async fn evolution_chain_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::EvolutionChainDetail, StatusCode> {
        unimplemented!()
    }

    /// List evolution triggers
    ///
    /// Evolution triggers are the events and conditions that cause a Pokémon to evolve. Check out [Bulbapedia](http://bulbapedia.bulbagarden.net/wiki/Methods_of_evolution) for greater detail.
    async fn evolution_trigger_list(
        _state: State<Self::State>,
        _query: types::EvolutionTriggerListQuery,
    ) -> Result<types::PaginatedEvolutionTriggerSummaryList, StatusCode> {
        unimplemented!()
    }

    /// Get evolution trigger
    ///
    /// Evolution triggers are the events and conditions that cause a Pokémon to evolve. Check out [Bulbapedia](http://bulbapedia.bulbagarden.net/wiki/Methods_of_evolution) for greater detail.
    async fn evolution_trigger_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::EvolutionTriggerDetail, StatusCode> {
        unimplemented!()
    }

    /// List evolution variables
    ///
    /// Evolution variables represent parameters (such as Encryption Constant and Personality Value) used in boolean expressions for form-branching evolutions. Check out [Bulbapedia](https://bulbapedia.bulbagarden.net/wiki/Personality_value) for greater detail.
    async fn evolution_variable_list(
        _state: State<Self::State>,
        _query: types::EvolutionVariableListQuery,
    ) -> Result<types::PaginatedEvolutionVariableSummaryList, StatusCode> {
        unimplemented!()
    }

    /// Get evolution variable
    ///
    /// Evolution variables represent parameters (such as Encryption Constant and Personality Value) used in boolean expressions for form-branching evolutions. Check out [Bulbapedia](https://bulbapedia.bulbagarden.net/wiki/Personality_value) for greater detail.
    async fn evolution_variable_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::EvolutionVariableDetail, StatusCode> {
        unimplemented!()
    }

    /// List genrations
    ///
    /// A generation is a grouping of the Pokémon games that separates them based on the Pokémon they include. In each generation, a new set of Pokémon, Moves, Abilities and Types that did not exist in the previous generation are released.
    async fn generation_list(
        _state: State<Self::State>,
        _query: types::GenerationListQuery,
    ) -> Result<types::PaginatedGenerationSummaryList, StatusCode> {
        unimplemented!()
    }

    /// Get genration
    ///
    /// A generation is a grouping of the Pokémon games that separates them based on the Pokémon they include. In each generation, a new set of Pokémon, Moves, Abilities and Types that did not exist in the previous generation are released.
    async fn generation_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::GenerationDetail, StatusCode> {
        unimplemented!()
    }

    /// List genders
    ///
    /// Genders were introduced in Generation II for the purposes of breeding Pokémon but can also result in visual differences or even different evolutionary lines. Check out [Bulbapedia](http://bulbapedia.bulbagarden.net/wiki/Gender) for greater detail.
    async fn gender_list(
        _state: State<Self::State>,
        _query: types::GenderListQuery,
    ) -> Result<types::PaginatedGenderSummaryList, StatusCode> {
        unimplemented!()
    }

    /// Get gender
    ///
    /// Genders were introduced in Generation II for the purposes of breeding Pokémon but can also result in visual differences or even different evolutionary lines. Check out [Bulbapedia](http://bulbapedia.bulbagarden.net/wiki/Gender) for greater detail.
    async fn gender_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::GenderDetail, StatusCode> {
        unimplemented!()
    }

    /// List growth rates
    ///
    /// Growth rates are the speed with which Pokémon gain levels through experience. Check out [Bulbapedia](http://bulbapedia.bulbagarden.net/wiki/Experience) for greater detail.
    async fn growth_rate_list(
        _state: State<Self::State>,
        _query: types::GrowthRateListQuery,
    ) -> Result<types::PaginatedGrowthRateSummaryList, StatusCode> {
        unimplemented!()
    }

    /// Get growth rate
    ///
    /// Growth rates are the speed with which Pokémon gain levels through experience. Check out [Bulbapedia](http://bulbapedia.bulbagarden.net/wiki/Experience) for greater detail.
    async fn growth_rate_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::GrowthRateDetail, StatusCode> {
        unimplemented!()
    }

    /// List items
    ///
    /// An item is an object in the games which the player can pick up, keep in their bag, and use in some manner. They have various uses, including healing, powering up, helping catch Pokémon, or to access a new area.
    async fn item_list(
        _state: State<Self::State>,
        _query: types::ItemListQuery,
    ) -> Result<types::PaginatedItemSummaryList, StatusCode> {
        unimplemented!()
    }

    /// Get item
    ///
    /// An item is an object in the games which the player can pick up, keep in their bag, and use in some manner. They have various uses, including healing, powering up, helping catch Pokémon, or to access a new area.
    async fn item_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::ItemDetail, StatusCode> {
        unimplemented!()
    }

    /// List item categories
    ///
    /// Item categories determine where items will be placed in the players bag.
    async fn item_category_list(
        _state: State<Self::State>,
        _query: types::ItemCategoryListQuery,
    ) -> Result<types::PaginatedItemCategorySummaryList, StatusCode> {
        unimplemented!()
    }

    /// Get item category
    ///
    /// Item categories determine where items will be placed in the players bag.
    async fn item_category_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::ItemCategoryDetail, StatusCode> {
        unimplemented!()
    }

    /// List item attributes
    ///
    /// Item attributes define particular aspects of items, e.g."usable in battle" or "consumable".
    async fn item_attribute_list(
        _state: State<Self::State>,
        _query: types::ItemAttributeListQuery,
    ) -> Result<types::PaginatedItemAttributeSummaryList, StatusCode> {
        unimplemented!()
    }

    /// Get item attribute
    ///
    /// Item attributes define particular aspects of items, e.g."usable in battle" or "consumable".
    async fn item_attribute_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::ItemAttributeDetail, StatusCode> {
        unimplemented!()
    }

    /// List item fling effects
    ///
    /// The various effects of the move"Fling" when used with different items.
    async fn item_fling_effect_list(
        _state: State<Self::State>,
        _query: types::ItemFlingEffectListQuery,
    ) -> Result<types::PaginatedItemFlingEffectSummaryList, StatusCode> {
        unimplemented!()
    }

    /// Get item fling effect
    ///
    /// The various effects of the move"Fling" when used with different items.
    async fn item_fling_effect_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::ItemFlingEffectDetail, StatusCode> {
        unimplemented!()
    }

    /// List item pockets
    ///
    /// Pockets within the players bag used for storing items by category.
    async fn item_pocket_list(
        _state: State<Self::State>,
        _query: types::ItemPocketListQuery,
    ) -> Result<types::PaginatedItemPocketSummaryList, StatusCode> {
        unimplemented!()
    }

    /// Get item pocket
    ///
    /// Pockets within the players bag used for storing items by category.
    async fn item_pocket_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::ItemPocketDetail, StatusCode> {
        unimplemented!()
    }

    /// List currencies
    ///
    /// Currencies used to buy items.
    async fn currency_list(
        _state: State<Self::State>,
        _query: types::CurrencyListQuery,
    ) -> Result<types::PaginatedCurrencySummaryList, StatusCode> {
        unimplemented!()
    }

    /// Get currency
    ///
    /// Currencies used to buy items.
    async fn currency_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::CurrencyDetail, StatusCode> {
        unimplemented!()
    }

    /// List languages
    ///
    /// Languages for translations of API resource information.
    async fn language_list(
        _state: State<Self::State>,
        _query: types::LanguageListQuery,
    ) -> Result<types::PaginatedLanguageSummaryList, StatusCode> {
        unimplemented!()
    }

    /// Get language
    ///
    /// Languages for translations of API resource information.
    async fn language_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::LanguageDetail, StatusCode> {
        unimplemented!()
    }

    /// List locations
    ///
    /// Locations that can be visited within the games. Locations make up sizable portions of regions, like cities or routes.
    async fn location_list(
        _state: State<Self::State>,
        _query: types::LocationListQuery,
    ) -> Result<types::PaginatedLocationSummaryList, StatusCode> {
        unimplemented!()
    }

    /// Get location
    ///
    /// Locations that can be visited within the games. Locations make up sizable portions of regions, like cities or routes.
    async fn location_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::LocationDetail, StatusCode> {
        unimplemented!()
    }

    /// List location areas
    ///
    /// Location areas are sections of areas, such as floors in a building or cave. Each area has its own set of possible Pokémon encounters.
    async fn location_area_list(
        _state: State<Self::State>,
        _query: types::LocationAreaListQuery,
    ) -> Result<types::PaginatedLocationAreaSummaryList, StatusCode> {
        unimplemented!()
    }

    /// Get location area
    ///
    /// Location areas are sections of areas, such as floors in a building or cave. Each area has its own set of possible Pokémon encounters.
    async fn location_area_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<i64>,
    ) -> Result<types::LocationAreaDetail, StatusCode> {
        unimplemented!()
    }

    /// List machines
    ///
    /// Machines are the representation of items that teach moves to Pokémon. They vary from version to version, so it is not certain that one specific TM or HM corresponds to a single Machine.
    async fn machine_list(
        _state: State<Self::State>,
        _query: types::MachineListQuery,
    ) -> Result<types::PaginatedMachineSummaryList, StatusCode> {
        unimplemented!()
    }

    /// Get machine
    ///
    /// Machines are the representation of items that teach moves to Pokémon. They vary from version to version, so it is not certain that one specific TM or HM corresponds to a single Machine.
    async fn machine_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::MachineDetail, StatusCode> {
        unimplemented!()
    }

    /// List moves
    ///
    /// Moves are the skills of Pokémon in battle. In battle, a Pokémon uses one move each turn. Some moves (including those learned by Hidden Machine) can be used outside of battle as well, usually for the purpose of removing obstacles or exploring new areas.
    async fn move_list(
        _state: State<Self::State>,
        _query: types::MoveListQuery,
    ) -> Result<types::PaginatedMoveSummaryList, StatusCode> {
        unimplemented!()
    }

    /// Get move
    ///
    /// Moves are the skills of Pokémon in battle. In battle, a Pokémon uses one move each turn. Some moves (including those learned by Hidden Machine) can be used outside of battle as well, usually for the purpose of removing obstacles or exploring new areas.
    async fn move_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::MoveDetail, StatusCode> {
        unimplemented!()
    }

    /// List move meta ailments
    ///
    /// Move Ailments are status conditions caused by moves used during battle. See [Bulbapedia](https://bulbapedia.bulbagarden.net/wiki/Status_condition) for greater detail.
    async fn move_ailment_list(
        _state: State<Self::State>,
        _query: types::MoveAilmentListQuery,
    ) -> Result<types::PaginatedMoveMetaAilmentSummaryList, StatusCode> {
        unimplemented!()
    }

    /// Get move meta ailment
    ///
    /// Move Ailments are status conditions caused by moves used during battle. See [Bulbapedia](https://bulbapedia.bulbagarden.net/wiki/Status_condition) for greater detail.
    async fn move_ailment_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::MoveMetaAilmentDetail, StatusCode> {
        unimplemented!()
    }

    /// List move battle styles
    ///
    /// Styles of moves when used in the Battle Palace. See [Bulbapedia](http://bulbapedia.bulbagarden.net/wiki/Battle_Frontier_(Generation_III)) for greater detail.
    async fn move_battle_style_list(
        _state: State<Self::State>,
        _query: types::MoveBattleStyleListQuery,
    ) -> Result<types::PaginatedMoveBattleStyleSummaryList, StatusCode> {
        unimplemented!()
    }

    /// Get move battle style
    ///
    /// Styles of moves when used in the Battle Palace. See [Bulbapedia](http://bulbapedia.bulbagarden.net/wiki/Battle_Frontier_(Generation_III)) for greater detail.
    async fn move_battle_style_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::MoveBattleStyleDetail, StatusCode> {
        unimplemented!()
    }

    /// List move meta categories
    ///
    /// Very general categories that loosely group move effects.
    async fn move_category_list(
        _state: State<Self::State>,
        _query: types::MoveCategoryListQuery,
    ) -> Result<types::PaginatedMoveMetaCategorySummaryList, StatusCode> {
        unimplemented!()
    }

    /// Get move meta category
    ///
    /// Very general categories that loosely group move effects.
    async fn move_category_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::MoveMetaCategoryDetail, StatusCode> {
        unimplemented!()
    }

    /// List move damage classes
    ///
    /// Damage classes moves can have, e.g. physical, special, or non-damaging.
    async fn move_damage_class_list(
        _state: State<Self::State>,
        _query: types::MoveDamageClassListQuery,
    ) -> Result<types::PaginatedMoveDamageClassSummaryList, StatusCode> {
        unimplemented!()
    }

    /// Get move damage class
    ///
    /// Damage classes moves can have, e.g. physical, special, or non-damaging.
    async fn move_damage_class_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::MoveDamageClassDetail, StatusCode> {
        unimplemented!()
    }

    /// List move learn methods
    ///
    /// Methods by which Pokémon can learn moves.
    async fn move_learn_method_list(
        _state: State<Self::State>,
        _query: types::MoveLearnMethodListQuery,
    ) -> Result<types::PaginatedMoveLearnMethodSummaryList, StatusCode> {
        unimplemented!()
    }

    /// Get move learn method
    ///
    /// Methods by which Pokémon can learn moves.
    async fn move_learn_method_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::MoveLearnMethodDetail, StatusCode> {
        unimplemented!()
    }

    /// List move targets
    ///
    /// Targets moves can be directed at during battle. Targets can be Pokémon, environments or even other moves.
    async fn move_target_list(
        _state: State<Self::State>,
        _query: types::MoveTargetListQuery,
    ) -> Result<types::PaginatedMoveTargetSummaryList, StatusCode> {
        unimplemented!()
    }

    /// Get move target
    ///
    /// Targets moves can be directed at during battle. Targets can be Pokémon, environments or even other moves.
    async fn move_target_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::MoveTargetDetail, StatusCode> {
        unimplemented!()
    }

    /// List natures
    ///
    /// Natures influence how a Pokémon's stats grow. See [Bulbapedia](http://bulbapedia.bulbagarden.net/wiki/Nature) for greater detail.
    async fn nature_list(
        _state: State<Self::State>,
        _query: types::NatureListQuery,
    ) -> Result<types::PaginatedNatureSummaryList, StatusCode> {
        unimplemented!()
    }

    /// Get nature
    ///
    /// Natures influence how a Pokémon's stats grow. See [Bulbapedia](http://bulbapedia.bulbagarden.net/wiki/Nature) for greater detail.
    async fn nature_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::NatureDetail, StatusCode> {
        unimplemented!()
    }

    /// List pal park areas
    ///
    /// Areas used for grouping Pokémon encounters in Pal Park. They're like habitats that are specific to Pal Park.
    async fn pal_park_area_list(
        _state: State<Self::State>,
        _query: types::PalParkAreaListQuery,
    ) -> Result<types::PaginatedPalParkAreaSummaryList, StatusCode> {
        unimplemented!()
    }

    /// Get pal park area
    ///
    /// Areas used for grouping Pokémon encounters in Pal Park. They're like habitats that are specific to Pal Park.
    async fn pal_park_area_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::PalParkAreaDetail, StatusCode> {
        unimplemented!()
    }

    /// List pokedex
    ///
    /// A Pokédex is a handheld electronic encyclopedia device; one which is capable of recording and retaining information of the various Pokémon in a given region with the exception of the national dex and some smaller dexes related to portions of a region. See [Bulbapedia](http://bulbapedia.bulbagarden.net/wiki/Pokedex) for greater detail.
    async fn pokedex_list(
        _state: State<Self::State>,
        _query: types::PokedexListQuery,
    ) -> Result<types::PaginatedPokedexSummaryList, StatusCode> {
        unimplemented!()
    }

    /// Get pokedex
    ///
    /// A Pokédex is a handheld electronic encyclopedia device; one which is capable of recording and retaining information of the various Pokémon in a given region with the exception of the national dex and some smaller dexes related to portions of a region. See [Bulbapedia](http://bulbapedia.bulbagarden.net/wiki/Pokedex) for greater detail.
    async fn pokedex_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::PokedexDetail, StatusCode> {
        unimplemented!()
    }

    /// List pokemon
    ///
    /// Pokémon are the creatures that inhabit the world of the Pokémon games. They can be caught using Pokéballs and trained by battling with other Pokémon. Each Pokémon belongs to a specific species but may take on a variant which makes it differ from other Pokémon of the same species, such as base stats, available abilities and typings. See [Bulbapedia](http://bulbapedia.bulbagarden.net/wiki/Pok%C3%A9mon_(species)) for greater detail.
    async fn pokemon_list(
        _state: State<Self::State>,
        _query: types::PokemonListQuery,
    ) -> Result<types::PaginatedPokemonSummaryList, StatusCode> {
        unimplemented!()
    }

    /// Get pokemon
    ///
    /// Pokémon are the creatures that inhabit the world of the Pokémon games. They can be caught using Pokéballs and trained by battling with other Pokémon. Each Pokémon belongs to a specific species but may take on a variant which makes it differ from other Pokémon of the same species, such as base stats, available abilities and typings. See [Bulbapedia](http://bulbapedia.bulbagarden.net/wiki/Pok%C3%A9mon_(species)) for greater detail.
    async fn pokemon_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::PokemonDetail, StatusCode> {
        unimplemented!()
    }

    /// List pokemon colors
    ///
    /// Colors used for sorting Pokémon in a Pokédex. The color listed in the Pokédex is usually the color most apparent or covering each Pokémon's body. No orange category exists; Pokémon that are primarily orange are listed as red or brown.
    async fn pokemon_color_list(
        _state: State<Self::State>,
        _query: types::PokemonColorListQuery,
    ) -> Result<types::PaginatedPokemonColorSummaryList, StatusCode> {
        unimplemented!()
    }

    /// Get pokemon color
    ///
    /// Colors used for sorting Pokémon in a Pokédex. The color listed in the Pokédex is usually the color most apparent or covering each Pokémon's body. No orange category exists; Pokémon that are primarily orange are listed as red or brown.
    async fn pokemon_color_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::PokemonColorDetail, StatusCode> {
        unimplemented!()
    }

    /// List pokemon forms
    ///
    /// Some Pokémon may appear in one of multiple, visually different forms. These differences are purely cosmetic. For variations within a Pokémon species, which do differ in more than just visuals, the 'Pokémon' entity is used to represent such a variety.
    async fn pokemon_form_list(
        _state: State<Self::State>,
        _query: types::PokemonFormListQuery,
    ) -> Result<types::PaginatedPokemonFormSummaryList, StatusCode> {
        unimplemented!()
    }

    /// Get pokemon form
    ///
    /// Some Pokémon may appear in one of multiple, visually different forms. These differences are purely cosmetic. For variations within a Pokémon species, which do differ in more than just visuals, the 'Pokémon' entity is used to represent such a variety.
    async fn pokemon_form_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::PokemonFormDetail, StatusCode> {
        unimplemented!()
    }

    /// List pokemom habitas
    ///
    /// Habitats are generally different terrain Pokémon can be found in but can also be areas designated for rare or legendary Pokémon.
    async fn pokemon_habitat_list(
        _state: State<Self::State>,
        _query: types::PokemonHabitatListQuery,
    ) -> Result<types::PaginatedPokemonHabitatSummaryList, StatusCode> {
        unimplemented!()
    }

    /// Get pokemom habita
    ///
    /// Habitats are generally different terrain Pokémon can be found in but can also be areas designated for rare or legendary Pokémon.
    async fn pokemon_habitat_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::PokemonHabitatDetail, StatusCode> {
        unimplemented!()
    }

    /// List pokemon shapes
    ///
    /// Shapes used for sorting Pokémon in a Pokédex.
    async fn pokemon_shape_list(
        _state: State<Self::State>,
        _query: types::PokemonShapeListQuery,
    ) -> Result<types::PaginatedPokemonShapeSummaryList, StatusCode> {
        unimplemented!()
    }

    /// Get pokemon shape
    ///
    /// Shapes used for sorting Pokémon in a Pokédex.
    async fn pokemon_shape_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::PokemonShapeDetail, StatusCode> {
        unimplemented!()
    }

    /// List pokemon species
    ///
    /// A Pokémon Species forms the basis for at least one Pokémon. Attributes of a Pokémon species are shared across all varieties of Pokémon within the species. A good example is Wormadam; Wormadam is the species which can be found in three different varieties, Wormadam-Trash, Wormadam-Sandy and Wormadam-Plant.
    async fn pokemon_species_list(
        _state: State<Self::State>,
        _query: types::PokemonSpeciesListQuery,
    ) -> Result<types::PaginatedPokemonSpeciesSummaryList, StatusCode> {
        unimplemented!()
    }

    /// Get pokemon species
    ///
    /// A Pokémon Species forms the basis for at least one Pokémon. Attributes of a Pokémon species are shared across all varieties of Pokémon within the species. A good example is Wormadam; Wormadam is the species which can be found in three different varieties, Wormadam-Trash, Wormadam-Sandy and Wormadam-Plant.
    async fn pokemon_species_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::PokemonSpeciesDetail, StatusCode> {
        unimplemented!()
    }

    /// List pokeathlon stats
    ///
    /// Pokeathlon Stats are different attributes of a Pokémon's performance in Pokéathlons. In Pokéathlons, competitions happen on different courses; one for each of the different Pokéathlon stats. See [Bulbapedia](http://bulbapedia.bulbagarden.net/wiki/Pok%C3%A9athlon) for greater detail.
    async fn pokeathlon_stat_list(
        _state: State<Self::State>,
        _query: types::PokeathlonStatListQuery,
    ) -> Result<types::PaginatedPokeathlonStatSummaryList, StatusCode> {
        unimplemented!()
    }

    /// Get pokeathlon stat
    ///
    /// Pokeathlon Stats are different attributes of a Pokémon's performance in Pokéathlons. In Pokéathlons, competitions happen on different courses; one for each of the different Pokéathlon stats. See [Bulbapedia](http://bulbapedia.bulbagarden.net/wiki/Pok%C3%A9athlon) for greater detail.
    async fn pokeathlon_stat_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::PokeathlonStatDetail, StatusCode> {
        unimplemented!()
    }

    /// List regions
    ///
    /// A region is an organized area of the Pokémon world. Most often, the main difference between regions is the species of Pokémon that can be encountered within them.
    async fn region_list(
        _state: State<Self::State>,
        _query: types::RegionListQuery,
    ) -> Result<types::PaginatedRegionSummaryList, StatusCode> {
        unimplemented!()
    }

    /// Get region
    ///
    /// A region is an organized area of the Pokémon world. Most often, the main difference between regions is the species of Pokémon that can be encountered within them.
    async fn region_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::RegionDetail, StatusCode> {
        unimplemented!()
    }

    /// List stats
    ///
    /// Stats determine certain aspects of battles. Each Pokémon has a value for each stat which grows as they gain levels and can be altered momentarily by effects in battles.
    async fn stat_list(
        _state: State<Self::State>,
        _query: types::StatListQuery,
    ) -> Result<types::PaginatedStatSummaryList, StatusCode> {
        unimplemented!()
    }

    /// Get stat
    ///
    /// Stats determine certain aspects of battles. Each Pokémon has a value for each stat which grows as they gain levels and can be altered momentarily by effects in battles.
    async fn stat_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::StatDetail, StatusCode> {
        unimplemented!()
    }

    /// List super contest effects
    ///
    /// Super contest effects refer to the effects of moves when used in super contests.
    async fn super_contest_effect_list(
        _state: State<Self::State>,
        _query: types::SuperContestEffectListQuery,
    ) -> Result<types::PaginatedSuperContestEffectSummaryList, StatusCode> {
        unimplemented!()
    }

    /// Get super contest effect
    ///
    /// Super contest effects refer to the effects of moves when used in super contests.
    async fn super_contest_effect_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::SuperContestEffectDetail, StatusCode> {
        unimplemented!()
    }

    /// List types
    ///
    /// Types are properties for Pokémon and their moves. Each type has three properties: which types of Pokémon it is super effective against, which types of Pokémon it is not very effective against, and which types of Pokémon it is completely ineffective against.
    async fn type_list(
        _state: State<Self::State>,
        _query: types::TypeListQuery,
    ) -> Result<types::PaginatedTypeSummaryList, StatusCode> {
        unimplemented!()
    }

    /// Get types
    ///
    /// Types are properties for Pokémon and their moves. Each type has three properties: which types of Pokémon it is super effective against, which types of Pokémon it is not very effective against, and which types of Pokémon it is completely ineffective against.
    async fn type_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::TypeDetail, StatusCode> {
        unimplemented!()
    }

    /// List versions
    ///
    /// Versions of the games, e.g., Red, Blue or Yellow.
    async fn version_list(
        _state: State<Self::State>,
        _query: types::VersionListQuery,
    ) -> Result<types::PaginatedVersionSummaryList, StatusCode> {
        unimplemented!()
    }

    /// Get version
    ///
    /// Versions of the games, e.g., Red, Blue or Yellow.
    async fn version_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::VersionDetail, StatusCode> {
        unimplemented!()
    }

    /// List version groups
    ///
    /// Version groups categorize highly similar versions of the games.
    async fn version_group_list(
        _state: State<Self::State>,
        _query: types::VersionGroupListQuery,
    ) -> Result<types::PaginatedVersionGroupSummaryList, StatusCode> {
        unimplemented!()
    }

    /// Get version group
    ///
    /// Version groups categorize highly similar versions of the games.
    async fn version_group_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::VersionGroupDetail, StatusCode> {
        unimplemented!()
    }

    /// Get pokemon encounter
    ///
    /// Handles Pokemon Encounters as a sub-resource.
    async fn pokemon_encounters_list(
        _state: State<Self::State>,
        _pokemon_id: axum::extract::Path<i64>,
    ) -> Result<types::PokemonEncountersListBody, StatusCode> {
        unimplemented!()
    }
}

fn main() {
    let _: axum::Router = poke_api_api::router::<Stub>().with_state(());
}

#[cfg(test)]
mod tests {
    use super::types::{Experience, LanguageSummary};
    use serde_json::json;

    // Scenario: Build the generated router with the example's stub implementation.
    // Guarantees: The full route table can be registered without a panic.
    #[test]
    fn builds_router() {
        super::main();
    }

    // Scenario: Round-trip a language with a 200-character name, then try an overlong name and an invalid URL.
    // Guarantees: The valid model decodes and encodes. Encoding rejects the overlong name, and decoding rejects the invalid URL.
    #[test]
    fn validates_string_length_and_url() {
        let mut language: LanguageSummary = serde_json::from_value(json!({
            "name": "é".repeat(200),
            "url": "https://pokeapi.co/api/v2/language/9/",
        }))
        .unwrap();
        assert!(serde_json::to_value(&language).is_ok());
        language.name.push('é');
        assert!(serde_json::to_value(&language).is_err());
        assert!(
            serde_json::from_value::<LanguageSummary>(json!({
                "name": "en",
                "url": "not a URL",
            }))
            .is_err()
        );
    }

    // Scenario: Decode experience records at levels 1 and 0, then try to encode a record at level 101.
    // Guarantees: Level 1 decodes successfully, level 0 is rejected on input, and level 101 is rejected on output.
    #[test]
    fn validates_integer_bounds_in_both_directions() {
        assert!(
            serde_json::from_value::<Experience>(json!({ "level": 1, "experience": 0 })).is_ok()
        );
        assert!(
            serde_json::from_value::<Experience>(json!({ "level": 0, "experience": 0 })).is_err()
        );
        assert!(
            serde_json::to_value(Experience {
                level: 101,
                experience: 0
            })
            .is_err()
        );
    }
}
