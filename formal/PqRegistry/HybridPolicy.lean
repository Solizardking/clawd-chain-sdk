import Lean

namespace PqRegistry

/-- Abstract authorization evidence, not a cryptographic verifier.
Each proposition must eventually be justified by concrete runtime checks. -/
structure HybridEvidence where
  ed25519Consent : Prop
  pqSignatureValid : Prop
  enrolledKey : Prop
  actionBound : Prop
  deploymentBound : Prop
  policyBound : Prop
  unexpired : Prop
  verifierApproved : Prop

/-- Authorization is conjunctive, with a current per-vault nonce.
Natural numbers model mathematical nonces; finite-width overflow is outside this model. -/
structure HybridAccepted (e : HybridEvidence) (current requested : Nat) : Prop where
  ed25519 : e.ed25519Consent
  pq : e.pqSignatureValid
  enrollment : e.enrolledKey
  action : e.actionBound
  deployment : e.deploymentBound
  policy : e.policyBound
  expiry : e.unexpired
  verifier : e.verifierApproved
  nonceMatches : requested = current

def hybridNextNonce (current : Nat) : Nat := current + 1

theorem hybrid_requires_both (e : HybridEvidence) (c r : Nat)
    (h : HybridAccepted e c r) : e.ed25519Consent ∧ e.pqSignatureValid :=
  ⟨h.ed25519, h.pq⟩

theorem hybrid_requires_enrolled_key (e : HybridEvidence) (c r : Nat)
    (h : HybridAccepted e c r) : e.enrolledKey := h.enrollment

theorem hybrid_requires_action_binding (e : HybridEvidence) (c r : Nat)
    (h : HybridAccepted e c r) : e.actionBound ∧ e.deploymentBound ∧ e.policyBound :=
  ⟨h.action, h.deployment, h.policy⟩

theorem hybrid_requires_live_approved_verifier (e : HybridEvidence) (c r : Nat)
    (h : HybridAccepted e c r) : e.unexpired ∧ e.verifierApproved :=
  ⟨h.expiry, h.verifier⟩

theorem hybrid_rejects_missing_pq (e : HybridEvidence) (c r : Nat)
    (missing : ¬ e.pqSignatureValid) : ¬ HybridAccepted e c r :=
  fun h => missing h.pq

theorem hybrid_rejects_missing_ed25519 (e : HybridEvidence) (c r : Nat)
    (missing : ¬ e.ed25519Consent) : ¬ HybridAccepted e c r :=
  fun h => missing h.ed25519

theorem hybrid_nonce_advances (c : Nat) : c < hybridNextNonce c := by
  unfold hybridNextNonce
  omega

/-- Conditional replay exclusion for a successfully consumed nonce.
Requires the implementation to persist the successor atomically and not reset it. -/
theorem hybrid_consumed_nonce_cannot_repeat (e e' : HybridEvidence) (c r : Nat)
    (h : HybridAccepted e c r) : ¬ HybridAccepted e' (hybridNextNonce c) r := by
  intro again
  have h1 := h.nonceMatches
  have h2 := again.nonceMatches
  unfold hybridNextNonce at h2
  omega

end PqRegistry
