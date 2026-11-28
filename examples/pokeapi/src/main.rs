//! Compile the full PokéAPI router with a stub for every handler.

pub mod poke_api_api;

use axum::extract::State;
use axum::http::StatusCode;
use poke_api_api::{PokeApiApi, types};

struct Stub;

impl PokeApiApi for Stub {
    type State = ();

    async fn meta_retrieve(
        _state: State<Self::State>,
    ) -> Result<types::PokeapiMetaResponse, StatusCode> {
        unimplemented!()
    }

    async fn ability_list(
        _state: State<Self::State>,
        _query: types::AbilityListQuery,
    ) -> Result<types::PaginatedAbilitySummaryList, StatusCode> {
        unimplemented!()
    }

    async fn ability_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::AbilityDetail, StatusCode> {
        unimplemented!()
    }

    async fn berry_list(
        _state: State<Self::State>,
        _query: types::BerryListQuery,
    ) -> Result<types::PaginatedBerrySummaryList, StatusCode> {
        unimplemented!()
    }

    async fn berry_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::BerryDetail, StatusCode> {
        unimplemented!()
    }

    async fn berry_firmness_list(
        _state: State<Self::State>,
        _query: types::BerryFirmnessListQuery,
    ) -> Result<types::PaginatedBerryFirmnessSummaryList, StatusCode> {
        unimplemented!()
    }

    async fn berry_firmness_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::BerryFirmnessDetail, StatusCode> {
        unimplemented!()
    }

    async fn berry_flavor_list(
        _state: State<Self::State>,
        _query: types::BerryFlavorListQuery,
    ) -> Result<types::PaginatedBerryFlavorSummaryList, StatusCode> {
        unimplemented!()
    }

    async fn berry_flavor_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::BerryFlavorDetail, StatusCode> {
        unimplemented!()
    }

    async fn characteristic_list(
        _state: State<Self::State>,
        _query: types::CharacteristicListQuery,
    ) -> Result<types::PaginatedCharacteristicSummaryList, StatusCode> {
        unimplemented!()
    }

    async fn characteristic_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::CharacteristicDetail, StatusCode> {
        unimplemented!()
    }

    async fn contest_type_list(
        _state: State<Self::State>,
        _query: types::ContestTypeListQuery,
    ) -> Result<types::PaginatedContestTypeSummaryList, StatusCode> {
        unimplemented!()
    }

    async fn contest_type_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::ContestTypeDetail, StatusCode> {
        unimplemented!()
    }

    async fn contest_effect_list(
        _state: State<Self::State>,
        _query: types::ContestEffectListQuery,
    ) -> Result<types::PaginatedContestEffectSummaryList, StatusCode> {
        unimplemented!()
    }

    async fn contest_effect_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::ContestEffectDetail, StatusCode> {
        unimplemented!()
    }

    async fn egg_group_list(
        _state: State<Self::State>,
        _query: types::EggGroupListQuery,
    ) -> Result<types::PaginatedEggGroupSummaryList, StatusCode> {
        unimplemented!()
    }

    async fn egg_group_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::EggGroupDetail, StatusCode> {
        unimplemented!()
    }

    async fn encounter_method_list(
        _state: State<Self::State>,
        _query: types::EncounterMethodListQuery,
    ) -> Result<types::PaginatedEncounterMethodSummaryList, StatusCode> {
        unimplemented!()
    }

    async fn encounter_method_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::EncounterMethodDetail, StatusCode> {
        unimplemented!()
    }

    async fn encounter_condition_list(
        _state: State<Self::State>,
        _query: types::EncounterConditionListQuery,
    ) -> Result<types::PaginatedEncounterConditionSummaryList, StatusCode> {
        unimplemented!()
    }

    async fn encounter_condition_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::EncounterConditionDetail, StatusCode> {
        unimplemented!()
    }

    async fn encounter_condition_value_list(
        _state: State<Self::State>,
        _query: types::EncounterConditionValueListQuery,
    ) -> Result<types::PaginatedEncounterConditionValueSummaryList, StatusCode> {
        unimplemented!()
    }

    async fn encounter_condition_value_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::EncounterConditionValueDetail, StatusCode> {
        unimplemented!()
    }

    async fn evolution_chain_list(
        _state: State<Self::State>,
        _query: types::EvolutionChainListQuery,
    ) -> Result<types::PaginatedEvolutionChainSummaryList, StatusCode> {
        unimplemented!()
    }

    async fn evolution_chain_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::EvolutionChainDetail, StatusCode> {
        unimplemented!()
    }

    async fn evolution_trigger_list(
        _state: State<Self::State>,
        _query: types::EvolutionTriggerListQuery,
    ) -> Result<types::PaginatedEvolutionTriggerSummaryList, StatusCode> {
        unimplemented!()
    }

    async fn evolution_trigger_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::EvolutionTriggerDetail, StatusCode> {
        unimplemented!()
    }

    async fn evolution_variable_list(
        _state: State<Self::State>,
        _query: types::EvolutionVariableListQuery,
    ) -> Result<types::PaginatedEvolutionVariableSummaryList, StatusCode> {
        unimplemented!()
    }

    async fn evolution_variable_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::EvolutionVariableDetail, StatusCode> {
        unimplemented!()
    }

    async fn generation_list(
        _state: State<Self::State>,
        _query: types::GenerationListQuery,
    ) -> Result<types::PaginatedGenerationSummaryList, StatusCode> {
        unimplemented!()
    }

    async fn generation_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::GenerationDetail, StatusCode> {
        unimplemented!()
    }

    async fn gender_list(
        _state: State<Self::State>,
        _query: types::GenderListQuery,
    ) -> Result<types::PaginatedGenderSummaryList, StatusCode> {
        unimplemented!()
    }

    async fn gender_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::GenderDetail, StatusCode> {
        unimplemented!()
    }

    async fn growth_rate_list(
        _state: State<Self::State>,
        _query: types::GrowthRateListQuery,
    ) -> Result<types::PaginatedGrowthRateSummaryList, StatusCode> {
        unimplemented!()
    }

    async fn growth_rate_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::GrowthRateDetail, StatusCode> {
        unimplemented!()
    }

    async fn item_list(
        _state: State<Self::State>,
        _query: types::ItemListQuery,
    ) -> Result<types::PaginatedItemSummaryList, StatusCode> {
        unimplemented!()
    }

    async fn item_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::ItemDetail, StatusCode> {
        unimplemented!()
    }

    async fn item_category_list(
        _state: State<Self::State>,
        _query: types::ItemCategoryListQuery,
    ) -> Result<types::PaginatedItemCategorySummaryList, StatusCode> {
        unimplemented!()
    }

    async fn item_category_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::ItemCategoryDetail, StatusCode> {
        unimplemented!()
    }

    async fn item_attribute_list(
        _state: State<Self::State>,
        _query: types::ItemAttributeListQuery,
    ) -> Result<types::PaginatedItemAttributeSummaryList, StatusCode> {
        unimplemented!()
    }

    async fn item_attribute_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::ItemAttributeDetail, StatusCode> {
        unimplemented!()
    }

    async fn item_fling_effect_list(
        _state: State<Self::State>,
        _query: types::ItemFlingEffectListQuery,
    ) -> Result<types::PaginatedItemFlingEffectSummaryList, StatusCode> {
        unimplemented!()
    }

    async fn item_fling_effect_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::ItemFlingEffectDetail, StatusCode> {
        unimplemented!()
    }

    async fn item_pocket_list(
        _state: State<Self::State>,
        _query: types::ItemPocketListQuery,
    ) -> Result<types::PaginatedItemPocketSummaryList, StatusCode> {
        unimplemented!()
    }

    async fn item_pocket_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::ItemPocketDetail, StatusCode> {
        unimplemented!()
    }

    async fn currency_list(
        _state: State<Self::State>,
        _query: types::CurrencyListQuery,
    ) -> Result<types::PaginatedCurrencySummaryList, StatusCode> {
        unimplemented!()
    }

    async fn currency_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::CurrencyDetail, StatusCode> {
        unimplemented!()
    }

    async fn language_list(
        _state: State<Self::State>,
        _query: types::LanguageListQuery,
    ) -> Result<types::PaginatedLanguageSummaryList, StatusCode> {
        unimplemented!()
    }

    async fn language_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::LanguageDetail, StatusCode> {
        unimplemented!()
    }

    async fn location_list(
        _state: State<Self::State>,
        _query: types::LocationListQuery,
    ) -> Result<types::PaginatedLocationSummaryList, StatusCode> {
        unimplemented!()
    }

    async fn location_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::LocationDetail, StatusCode> {
        unimplemented!()
    }

    async fn location_area_list(
        _state: State<Self::State>,
        _query: types::LocationAreaListQuery,
    ) -> Result<types::PaginatedLocationAreaSummaryList, StatusCode> {
        unimplemented!()
    }

    async fn location_area_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<i64>,
    ) -> Result<types::LocationAreaDetail, StatusCode> {
        unimplemented!()
    }

    async fn machine_list(
        _state: State<Self::State>,
        _query: types::MachineListQuery,
    ) -> Result<types::PaginatedMachineSummaryList, StatusCode> {
        unimplemented!()
    }

    async fn machine_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::MachineDetail, StatusCode> {
        unimplemented!()
    }

    async fn move_list(
        _state: State<Self::State>,
        _query: types::MoveListQuery,
    ) -> Result<types::PaginatedMoveSummaryList, StatusCode> {
        unimplemented!()
    }

    async fn move_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::MoveDetail, StatusCode> {
        unimplemented!()
    }

    async fn move_ailment_list(
        _state: State<Self::State>,
        _query: types::MoveAilmentListQuery,
    ) -> Result<types::PaginatedMoveMetaAilmentSummaryList, StatusCode> {
        unimplemented!()
    }

    async fn move_ailment_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::MoveMetaAilmentDetail, StatusCode> {
        unimplemented!()
    }

    async fn move_battle_style_list(
        _state: State<Self::State>,
        _query: types::MoveBattleStyleListQuery,
    ) -> Result<types::PaginatedMoveBattleStyleSummaryList, StatusCode> {
        unimplemented!()
    }

    async fn move_battle_style_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::MoveBattleStyleDetail, StatusCode> {
        unimplemented!()
    }

    async fn move_category_list(
        _state: State<Self::State>,
        _query: types::MoveCategoryListQuery,
    ) -> Result<types::PaginatedMoveMetaCategorySummaryList, StatusCode> {
        unimplemented!()
    }

    async fn move_category_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::MoveMetaCategoryDetail, StatusCode> {
        unimplemented!()
    }

    async fn move_damage_class_list(
        _state: State<Self::State>,
        _query: types::MoveDamageClassListQuery,
    ) -> Result<types::PaginatedMoveDamageClassSummaryList, StatusCode> {
        unimplemented!()
    }

    async fn move_damage_class_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::MoveDamageClassDetail, StatusCode> {
        unimplemented!()
    }

    async fn move_learn_method_list(
        _state: State<Self::State>,
        _query: types::MoveLearnMethodListQuery,
    ) -> Result<types::PaginatedMoveLearnMethodSummaryList, StatusCode> {
        unimplemented!()
    }

    async fn move_learn_method_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::MoveLearnMethodDetail, StatusCode> {
        unimplemented!()
    }

    async fn move_target_list(
        _state: State<Self::State>,
        _query: types::MoveTargetListQuery,
    ) -> Result<types::PaginatedMoveTargetSummaryList, StatusCode> {
        unimplemented!()
    }

    async fn move_target_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::MoveTargetDetail, StatusCode> {
        unimplemented!()
    }

    async fn nature_list(
        _state: State<Self::State>,
        _query: types::NatureListQuery,
    ) -> Result<types::PaginatedNatureSummaryList, StatusCode> {
        unimplemented!()
    }

    async fn nature_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::NatureDetail, StatusCode> {
        unimplemented!()
    }

    async fn pal_park_area_list(
        _state: State<Self::State>,
        _query: types::PalParkAreaListQuery,
    ) -> Result<types::PaginatedPalParkAreaSummaryList, StatusCode> {
        unimplemented!()
    }

    async fn pal_park_area_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::PalParkAreaDetail, StatusCode> {
        unimplemented!()
    }

    async fn pokedex_list(
        _state: State<Self::State>,
        _query: types::PokedexListQuery,
    ) -> Result<types::PaginatedPokedexSummaryList, StatusCode> {
        unimplemented!()
    }

    async fn pokedex_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::PokedexDetail, StatusCode> {
        unimplemented!()
    }

    async fn pokemon_list(
        _state: State<Self::State>,
        _query: types::PokemonListQuery,
    ) -> Result<types::PaginatedPokemonSummaryList, StatusCode> {
        unimplemented!()
    }

    async fn pokemon_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::PokemonDetail, StatusCode> {
        unimplemented!()
    }

    async fn pokemon_color_list(
        _state: State<Self::State>,
        _query: types::PokemonColorListQuery,
    ) -> Result<types::PaginatedPokemonColorSummaryList, StatusCode> {
        unimplemented!()
    }

    async fn pokemon_color_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::PokemonColorDetail, StatusCode> {
        unimplemented!()
    }

    async fn pokemon_form_list(
        _state: State<Self::State>,
        _query: types::PokemonFormListQuery,
    ) -> Result<types::PaginatedPokemonFormSummaryList, StatusCode> {
        unimplemented!()
    }

    async fn pokemon_form_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::PokemonFormDetail, StatusCode> {
        unimplemented!()
    }

    async fn pokemon_habitat_list(
        _state: State<Self::State>,
        _query: types::PokemonHabitatListQuery,
    ) -> Result<types::PaginatedPokemonHabitatSummaryList, StatusCode> {
        unimplemented!()
    }

    async fn pokemon_habitat_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::PokemonHabitatDetail, StatusCode> {
        unimplemented!()
    }

    async fn pokemon_shape_list(
        _state: State<Self::State>,
        _query: types::PokemonShapeListQuery,
    ) -> Result<types::PaginatedPokemonShapeSummaryList, StatusCode> {
        unimplemented!()
    }

    async fn pokemon_shape_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::PokemonShapeDetail, StatusCode> {
        unimplemented!()
    }

    async fn pokemon_species_list(
        _state: State<Self::State>,
        _query: types::PokemonSpeciesListQuery,
    ) -> Result<types::PaginatedPokemonSpeciesSummaryList, StatusCode> {
        unimplemented!()
    }

    async fn pokemon_species_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::PokemonSpeciesDetail, StatusCode> {
        unimplemented!()
    }

    async fn pokeathlon_stat_list(
        _state: State<Self::State>,
        _query: types::PokeathlonStatListQuery,
    ) -> Result<types::PaginatedPokeathlonStatSummaryList, StatusCode> {
        unimplemented!()
    }

    async fn pokeathlon_stat_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::PokeathlonStatDetail, StatusCode> {
        unimplemented!()
    }

    async fn region_list(
        _state: State<Self::State>,
        _query: types::RegionListQuery,
    ) -> Result<types::PaginatedRegionSummaryList, StatusCode> {
        unimplemented!()
    }

    async fn region_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::RegionDetail, StatusCode> {
        unimplemented!()
    }

    async fn stat_list(
        _state: State<Self::State>,
        _query: types::StatListQuery,
    ) -> Result<types::PaginatedStatSummaryList, StatusCode> {
        unimplemented!()
    }

    async fn stat_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::StatDetail, StatusCode> {
        unimplemented!()
    }

    async fn super_contest_effect_list(
        _state: State<Self::State>,
        _query: types::SuperContestEffectListQuery,
    ) -> Result<types::PaginatedSuperContestEffectSummaryList, StatusCode> {
        unimplemented!()
    }

    async fn super_contest_effect_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::SuperContestEffectDetail, StatusCode> {
        unimplemented!()
    }

    async fn type_list(
        _state: State<Self::State>,
        _query: types::TypeListQuery,
    ) -> Result<types::PaginatedTypeSummaryList, StatusCode> {
        unimplemented!()
    }

    async fn type_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::TypeDetail, StatusCode> {
        unimplemented!()
    }

    async fn version_list(
        _state: State<Self::State>,
        _query: types::VersionListQuery,
    ) -> Result<types::PaginatedVersionSummaryList, StatusCode> {
        unimplemented!()
    }

    async fn version_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::VersionDetail, StatusCode> {
        unimplemented!()
    }

    async fn version_group_list(
        _state: State<Self::State>,
        _query: types::VersionGroupListQuery,
    ) -> Result<types::PaginatedVersionGroupSummaryList, StatusCode> {
        unimplemented!()
    }

    async fn version_group_retrieve(
        _state: State<Self::State>,
        _id: axum::extract::Path<String>,
    ) -> Result<types::VersionGroupDetail, StatusCode> {
        unimplemented!()
    }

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
