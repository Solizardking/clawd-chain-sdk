import PqRegistry.HybridPolicy

namespace PqRegistry

/-!
Offline model-to-model correspondence only. Observed booleans are abstract
inputs, not trusted runtime attestations or cryptographic verification results.
No asset state, account memory, CPI, signing or deployment is modeled.
-/

structure HybridObservation where
  consent : Bool
  signatureValid : Bool
  enrolled : Bool
  actionBound : Bool
  deploymentBound : Bool
  policyBound : Bool
  unexpired : Bool
  verifierApproved : Bool

def hybridObservedEvidence (o : HybridObservation) : HybridEvidence where
  ed25519Consent := o.consent = true
  pqSignatureValid := o.signatureValid = true
  enrolledKey := o.enrolled = true
  actionBound := o.actionBound = true
  deploymentBound := o.deploymentBound = true
  policyBound := o.policyBound = true
  unexpired := o.unexpired = true
  verifierApproved := o.verifierApproved = true

def hybridObservationPass (o : HybridObservation) (current requested : Nat) : Bool :=
  decide (o.consent = true ∧ o.signatureValid = true ∧ o.enrolled = true ∧
    o.actionBound = true ∧ o.deploymentBound = true ∧ o.policyBound = true ∧
    o.unexpired = true ∧ o.verifierApproved = true ∧ requested = current)

theorem hybrid_observation_refines_acceptance (o : HybridObservation) (c r : Nat)
    (h : hybridObservationPass o c r = true) :
    HybridAccepted (hybridObservedEvidence o) c r := by
  unfold hybridObservationPass at h
  rcases of_decide_eq_true h with ⟨hc, hs, he, ha, hd, hp, ht, hv, hn⟩
  exact ⟨hc, hs, he, ha, hd, hp, ht, hv, hn⟩

theorem hybrid_acceptance_refines_observation (o : HybridObservation) (c r : Nat)
    (h : HybridAccepted (hybridObservedEvidence o) c r) :
    hybridObservationPass o c r = true := by
  unfold hybridObservationPass
  exact decide_eq_true ⟨h.ed25519, h.pq, h.enrollment, h.action,
    h.deployment, h.policy, h.expiry, h.verifier, h.nonceMatches⟩

structure HybridModelState where
  nonce : Nat
  commits : Nat
  deriving DecidableEq, Repr

/-- Maximum representable u64 nonce. It is terminal, never consumed. -/
def hybridNonceLimit : Nat := 18446744073709551615

/-- A successful abstract event advances both counters together.
The commits counter is a mathematical event count, not a balance or asset. -/
def hybridModelStep (o : HybridObservation) (s : HybridModelState)
    (requested : Nat) : Option HybridModelState :=
  if hybridObservationPass o s.nonce requested = true ∧ s.nonce < hybridNonceLimit
  then some { nonce := s.nonce + 1, commits := s.commits + 1 }
  else none

def hybridModelApply (o : HybridObservation) (s : HybridModelState)
    (requested : Nat) : HybridModelState :=
  (hybridModelStep o s requested).getD s

theorem hybrid_model_step_refines (o : HybridObservation) (s t : HybridModelState)
    (r : Nat) (h : hybridModelStep o s r = some t) :
    HybridAccepted (hybridObservedEvidence o) s.nonce r ∧
      t.nonce = s.nonce + 1 ∧ t.commits = s.commits + 1 ∧
      s.nonce < hybridNonceLimit := by
  by_cases hp : hybridObservationPass o s.nonce r = true ∧ s.nonce < hybridNonceLimit
  · have he : some ({ nonce := s.nonce + 1, commits := s.commits + 1 } : HybridModelState) =
        some t := by simpa [hybridModelStep, hp] using h
    have ht := Option.some.inj he
    subst t
    exact ⟨hybrid_observation_refines_acceptance o s.nonce r hp.1, rfl, rfl, hp.2⟩
  · simp [hybridModelStep, hp] at h

theorem hybrid_model_failure_unchanged (o : HybridObservation) (s : HybridModelState)
    (r : Nat) (h : hybridModelStep o s r = none) :
    hybridModelApply o s r = s := by
  simp [hybridModelApply, h]

theorem hybrid_model_nonce_bounded (o : HybridObservation) (s t : HybridModelState)
    (r : Nat) (h : hybridModelStep o s r = some t) :
    t.nonce ≤ hybridNonceLimit := by
  have h' := hybrid_model_step_refines o s t r h
  rw [h'.2.1]
  exact Nat.succ_le_of_lt h'.2.2.2

theorem hybrid_model_exhaustion_rejects (o : HybridObservation) (s : HybridModelState)
    (r : Nat) (h : hybridNonceLimit ≤ s.nonce) :
    hybridModelStep o s r = none := by
  have hn : ¬ s.nonce < hybridNonceLimit := Nat.not_lt.mpr h
  simp [hybridModelStep, hn]

theorem hybrid_model_replay_excluded (o o' : HybridObservation)
    (s t : HybridModelState) (r : Nat)
    (h : hybridModelStep o s r = some t) :
    hybridModelStep o' t r = none := by
  have hs := hybrid_model_step_refines o s t r h
  have hn : ¬ r = t.nonce := by
    have h1 := hs.1.nonceMatches
    have h2 := hs.2.1
    omega
  have ho : ¬ hybridObservationPass o' t.nonce r = true := by
    intro hp
    exact hn (hybrid_observation_refines_acceptance o' t.nonce r hp).nonceMatches
  simp [hybridModelStep, ho]

theorem hybrid_model_commit_visible (o : HybridObservation) (s t : HybridModelState)
    (r : Nat) (h : hybridModelStep o s r = some t) :
    hybridModelApply o s r = t := by
  simp [hybridModelApply, h]

end PqRegistry
