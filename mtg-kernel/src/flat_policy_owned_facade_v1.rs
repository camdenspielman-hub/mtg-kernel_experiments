//! Pub mirrors of the crate-private owned-buffer bridge of flat_policy_v1.rs and flat_policy_v2.rs,
//! for code that mtg-kernel-train compiles. Those two files stay byte-identical (build.rs pins them),
//! so the training crate reaches `FlatScoringOwnedBuffersV1/V2` and
//! `encode_current_flat_scoring_decision_owned_v1/v2` (and the FlatV3, V4 and V9 siblings) through
//! these wrappers. Each wrapper rebuilds the internal struct by reborrowing the same 10 fields and
//! makes one forwarding call.

/// Pub mirror of `crate::flat_policy_v1::FlatScoringOwnedBuffersV1` (the same 10 `pub` fields).
pub struct FlatScoringOwnedBuffersPubV1<'a> {
    pub objects: &'a mut Vec<crate::flat_policy_v1::FlatObjectCoreV1>,
    pub relations: &'a mut Vec<crate::flat_policy_v1::FlatRelationV1>,
    pub object_subtypes: &'a mut Vec<crate::flat_policy_v1::FlatObjectSubtypeV1>,
    pub ability_uses: &'a mut Vec<crate::flat_policy_v1::FlatObjectAbilityUseV1>,
    pub goads: &'a mut Vec<crate::flat_policy_v1::FlatObjectGoadV1>,
    pub completed_dungeons: &'a mut Vec<crate::flat_policy_v1::FlatCompletedDungeonV1>,
    pub effect_subtype_changes: &'a mut Vec<crate::flat_policy_v1::FlatEffectSubtypeChangeV1>,
    pub context_path_elements: &'a mut Vec<crate::flat_policy_v1::FlatContextPathElementV1>,
    pub actions: &'a mut Vec<crate::flat_policy_v1::FlatScorerActionCoreV1>,
    pub action_refs: &'a mut Vec<crate::flat_policy_v1::FlatScorerActionRefV1>,
}

impl crate::rl_session::FastActorSessionV1 {
    pub fn encode_current_flat_scoring_decision_owned_pub_v1(
        &self,
        expected: crate::rl_session::FastActorDecisionV1,
        encoder: &mut crate::flat_policy_v1::FlatDecisionEncoderV1,
        buffers: &mut FlatScoringOwnedBuffersPubV1<'_>,
    ) -> Result<crate::flat_policy_v1::FlatDecisionV1, crate::flat_policy_v1::FlatDecisionErrorV1>
    {
        self.encode_current_flat_scoring_decision_owned_v1(
            expected,
            encoder,
            &mut crate::flat_policy_v1::FlatScoringOwnedBuffersV1 {
                objects: &mut *buffers.objects,
                relations: &mut *buffers.relations,
                object_subtypes: &mut *buffers.object_subtypes,
                ability_uses: &mut *buffers.ability_uses,
                goads: &mut *buffers.goads,
                completed_dungeons: &mut *buffers.completed_dungeons,
                effect_subtype_changes: &mut *buffers.effect_subtype_changes,
                context_path_elements: &mut *buffers.context_path_elements,
                actions: &mut *buffers.actions,
                action_refs: &mut *buffers.action_refs,
            },
        )
    }
}

impl<'a> crate::flat_policy_v1::FlatScoringDecisionViewV1<'a> {
    #[allow(clippy::too_many_arguments)]
    pub fn new_pub(
        globals: &'a crate::flat_policy_v1::FlatGlobalsV1,
        objects: &'a [crate::flat_policy_v1::FlatObjectCoreV1],
        relations: &'a [crate::flat_policy_v1::FlatRelationV1],
        object_subtypes: &'a [crate::flat_policy_v1::FlatObjectSubtypeV1],
        ability_uses: &'a [crate::flat_policy_v1::FlatObjectAbilityUseV1],
        goads: &'a [crate::flat_policy_v1::FlatObjectGoadV1],
        completed_dungeons: &'a [crate::flat_policy_v1::FlatCompletedDungeonV1],
        effect_subtype_changes: &'a [crate::flat_policy_v1::FlatEffectSubtypeChangeV1],
        context_path_elements: &'a [crate::flat_policy_v1::FlatContextPathElementV1],
        actions: &'a [crate::flat_policy_v1::FlatScorerActionCoreV1],
        action_refs: &'a [crate::flat_policy_v1::FlatScorerActionRefV1],
    ) -> Self {
        Self::new(
            globals,
            objects,
            relations,
            object_subtypes,
            ability_uses,
            goads,
            completed_dungeons,
            effect_subtype_changes,
            context_path_elements,
            actions,
            action_refs,
        )
    }
}

/// Pub mirror of `crate::flat_policy_v2::FlatScoringOwnedBuffersV2` (the same 10 `pub` fields).
pub struct FlatScoringOwnedBuffersPubV2<'a> {
    pub objects: &'a mut Vec<crate::flat_policy_v2::FlatObjectCoreV2>,
    pub relations: &'a mut Vec<crate::flat_policy_v2::FlatRelationV2>,
    pub object_subtypes: &'a mut Vec<crate::flat_policy_v2::FlatObjectSubtypeV2>,
    pub ability_uses: &'a mut Vec<crate::flat_policy_v2::FlatObjectAbilityUseV2>,
    pub goads: &'a mut Vec<crate::flat_policy_v2::FlatObjectGoadV2>,
    pub completed_dungeons: &'a mut Vec<crate::flat_policy_v2::FlatCompletedDungeonV2>,
    pub effect_subtype_changes: &'a mut Vec<crate::flat_policy_v2::FlatEffectSubtypeChangeV2>,
    pub context_path_elements: &'a mut Vec<crate::flat_policy_v2::FlatContextPathElementV2>,
    pub actions: &'a mut Vec<crate::flat_policy_v2::FlatScorerActionCoreV2>,
    pub action_refs: &'a mut Vec<crate::flat_policy_v2::FlatScorerActionRefV2>,
}

impl crate::rl_session::FastActorSessionV1 {
    pub fn encode_current_flat_scoring_decision_owned_pub_v2(
        &self,
        expected: crate::rl_session::FastActorDecisionV1,
        encoder: &mut crate::flat_policy_v2::FlatDecisionEncoderV2,
        buffers: &mut FlatScoringOwnedBuffersPubV2<'_>,
    ) -> Result<crate::flat_policy_v2::FlatDecisionV2, crate::flat_policy_v2::FlatDecisionErrorV2>
    {
        self.encode_current_flat_scoring_decision_owned_v2(
            expected,
            encoder,
            &mut crate::flat_policy_v2::FlatScoringOwnedBuffersV2 {
                objects: &mut *buffers.objects,
                relations: &mut *buffers.relations,
                object_subtypes: &mut *buffers.object_subtypes,
                ability_uses: &mut *buffers.ability_uses,
                goads: &mut *buffers.goads,
                completed_dungeons: &mut *buffers.completed_dungeons,
                effect_subtype_changes: &mut *buffers.effect_subtype_changes,
                context_path_elements: &mut *buffers.context_path_elements,
                actions: &mut *buffers.actions,
                action_refs: &mut *buffers.action_refs,
            },
        )
    }
}

impl<'a> crate::flat_policy_v2::FlatScoringDecisionViewV2<'a> {
    #[allow(clippy::too_many_arguments)]
    pub fn new_pub(
        globals: &'a crate::flat_policy_v2::FlatGlobalsV2,
        objects: &'a [crate::flat_policy_v2::FlatObjectCoreV2],
        relations: &'a [crate::flat_policy_v2::FlatRelationV2],
        object_subtypes: &'a [crate::flat_policy_v2::FlatObjectSubtypeV2],
        ability_uses: &'a [crate::flat_policy_v2::FlatObjectAbilityUseV2],
        goads: &'a [crate::flat_policy_v2::FlatObjectGoadV2],
        completed_dungeons: &'a [crate::flat_policy_v2::FlatCompletedDungeonV2],
        effect_subtype_changes: &'a [crate::flat_policy_v2::FlatEffectSubtypeChangeV2],
        context_path_elements: &'a [crate::flat_policy_v2::FlatContextPathElementV2],
        actions: &'a [crate::flat_policy_v2::FlatScorerActionCoreV2],
        action_refs: &'a [crate::flat_policy_v2::FlatScorerActionRefV2],
    ) -> Self {
        Self::new(
            globals,
            objects,
            relations,
            object_subtypes,
            ability_uses,
            goads,
            completed_dungeons,
            effect_subtype_changes,
            context_path_elements,
            actions,
            action_refs,
        )
    }
}

// The FlatV3, V4 and V9 siblings of the bridge (flat_policy_v3.rs, flat_policy_v4.rs and
// flat_policy_v6.rs) also take the crate-private FlatScoringOwnedBuffersV2, so they get the same
// forwarding wrapper as `encode_current_flat_scoring_decision_owned_pub_v2`.
impl crate::rl_session::FastActorSessionV1 {
    pub fn encode_current_flat_scoring_decision_owned_pub_v3(
        &self,
        expected: crate::rl_session::FastActorDecisionV1,
        encoder: &mut crate::flat_policy_v3::FlatDecisionEncoderV3,
        buffers: &mut FlatScoringOwnedBuffersPubV2<'_>,
    ) -> Result<crate::flat_policy_v3::FlatDecisionV3, crate::flat_policy_v2::FlatDecisionErrorV2>
    {
        self.encode_current_flat_scoring_decision_owned_v3(
            expected,
            encoder,
            &mut crate::flat_policy_v2::FlatScoringOwnedBuffersV2 {
                objects: &mut *buffers.objects,
                relations: &mut *buffers.relations,
                object_subtypes: &mut *buffers.object_subtypes,
                ability_uses: &mut *buffers.ability_uses,
                goads: &mut *buffers.goads,
                completed_dungeons: &mut *buffers.completed_dungeons,
                effect_subtype_changes: &mut *buffers.effect_subtype_changes,
                context_path_elements: &mut *buffers.context_path_elements,
                actions: &mut *buffers.actions,
                action_refs: &mut *buffers.action_refs,
            },
        )
    }

    pub fn encode_current_flat_scoring_decision_owned_pub_v4(
        &self,
        expected: crate::rl_session::FastActorDecisionV1,
        encoder: &mut crate::flat_policy_v4::FlatDecisionEncoderV4,
        buffers: &mut FlatScoringOwnedBuffersPubV2<'_>,
    ) -> Result<crate::flat_policy_v4::FlatDecisionV4, crate::flat_policy_v2::FlatDecisionErrorV2>
    {
        self.encode_current_flat_scoring_decision_owned_v4(
            expected,
            encoder,
            &mut crate::flat_policy_v2::FlatScoringOwnedBuffersV2 {
                objects: &mut *buffers.objects,
                relations: &mut *buffers.relations,
                object_subtypes: &mut *buffers.object_subtypes,
                ability_uses: &mut *buffers.ability_uses,
                goads: &mut *buffers.goads,
                completed_dungeons: &mut *buffers.completed_dungeons,
                effect_subtype_changes: &mut *buffers.effect_subtype_changes,
                context_path_elements: &mut *buffers.context_path_elements,
                actions: &mut *buffers.actions,
                action_refs: &mut *buffers.action_refs,
            },
        )
    }

    pub fn encode_current_flat_scoring_decision_owned_pub_v9(
        &self,
        expected: crate::rl_session::FastActorDecisionV1,
        encoder: &mut crate::flat_policy_v4::FlatDecisionEncoderV4,
        buffers: &mut FlatScoringOwnedBuffersPubV2<'_>,
    ) -> Result<crate::flat_policy_v6::FlatDecisionV9, crate::flat_policy_v2::FlatDecisionErrorV2>
    {
        self.encode_current_flat_scoring_decision_owned_v9(
            expected,
            encoder,
            &mut crate::flat_policy_v2::FlatScoringOwnedBuffersV2 {
                objects: &mut *buffers.objects,
                relations: &mut *buffers.relations,
                object_subtypes: &mut *buffers.object_subtypes,
                ability_uses: &mut *buffers.ability_uses,
                goads: &mut *buffers.goads,
                completed_dungeons: &mut *buffers.completed_dungeons,
                effect_subtype_changes: &mut *buffers.effect_subtype_changes,
                context_path_elements: &mut *buffers.context_path_elements,
                actions: &mut *buffers.actions,
                action_refs: &mut *buffers.action_refs,
            },
        )
    }
}

// The spell-target adapter (rl_session/v3_spell_target_adapter_v1.rs) takes the same crate-private
// FlatScoringOwnedBuffersV2; paired_bo1_harness_v1 reaches it through this forwarding wrapper, which
// is compiled under the adapter's own cfg.
#[cfg(any(test, feature = "experimental-burn-net8-packed-cuda-v1"))]
impl crate::rl_session::FastActorSessionV1 {
    pub fn encode_v3_spell_target_adapter_pub_v1(
        &self,
        expected: crate::rl_session::FastActorDecisionV1,
        encoder: &mut crate::flat_policy_v3::FlatDecisionEncoderV3,
        buffers: &mut FlatScoringOwnedBuffersPubV2<'_>,
    ) -> Result<
        (crate::flat_policy_v3::FlatDecisionV3, bool),
        crate::flat_policy_v2::FlatDecisionErrorV2,
    > {
        self.encode_v3_spell_target_adapter_v1(
            expected,
            encoder,
            &mut crate::flat_policy_v2::FlatScoringOwnedBuffersV2 {
                objects: &mut *buffers.objects,
                relations: &mut *buffers.relations,
                object_subtypes: &mut *buffers.object_subtypes,
                ability_uses: &mut *buffers.ability_uses,
                goads: &mut *buffers.goads,
                completed_dungeons: &mut *buffers.completed_dungeons,
                effect_subtype_changes: &mut *buffers.effect_subtype_changes,
                context_path_elements: &mut *buffers.context_path_elements,
                actions: &mut *buffers.actions,
                action_refs: &mut *buffers.action_refs,
            },
        )
    }
}
