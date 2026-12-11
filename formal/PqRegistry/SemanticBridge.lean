import PqRegistry.Representation

/-!
Semantic composition obligations, not a translation of Rust or an sBPF
interpreter. All observations concern the decoded-input, committed-state
boundary. Actual source and executable relations must be independently
defined, tied to exact artifacts, and checked against these obligations.
Additional runtime errors, raw-input parsing, divergence and resource
exhaustion need an explicit domain/observation treatment.
-/

namespace PqRegistry

abbrev ObservedStep (S : Type) :=
  Env → Call → Ix → S → Except Err Unit → S → Prop

def ModelObserved : ObservedStep State :=
  fun env c ix s outcome post =>
    match step env s c ix with
    | .ok next => outcome = .ok () ∧ post = next
    | .error e => outcome = .error e ∧ post = s

def ForwardSimulation {A B : Type} (source : ObservedStep A)
    (target : ObservedStep B) (related : A → B → Prop) : Prop :=
  ∀ env c ix a b outcome a',
    related a b → source env c ix a outcome a' →
    ∃ b', target env c ix b outcome b' ∧ related a' b'

def RelatedComposition {A B C : Type} (ab : A → B → Prop)
    (bc : B → C → Prop) : A → C → Prop :=
  fun a c => ∃ b, ab a b ∧ bc b c

/-- A separate obligation: an empty concrete relation is not a meaningful
    verification result. The domain itself must be justified independently. -/
def ObservationCoverage {A : Type} (run : ObservedStep A)
    (domain : Env → Call → Ix → A → Prop) : Prop :=
  ∀ env c ix a, domain env c ix a →
    ∃ outcome a', run env c ix a outcome a'

theorem compose_registry_simulation {A B C : Type}
    {runA : ObservedStep A} {runB : ObservedStep B} {runC : ObservedStep C}
    {ab : A → B → Prop} {bc : B → C → Prop}
    (hAB : ForwardSimulation runA runB ab)
    (hBC : ForwardSimulation runB runC bc) :
    ForwardSimulation runA runC (RelatedComposition ab bc) := by
  intro env c ix a z outcome a' hRel hRun
  obtain ⟨b, h1, h2⟩ := hRel
  obtain ⟨b', hbRun, hbRel⟩ := hAB env c ix a b outcome a' h1 hRun
  obtain ⟨z', hzRun, hzRel⟩ := hBC env c ix b z outcome b' h2 hbRun
  exact ⟨z', hzRun, ⟨b', hbRel, hzRel⟩⟩

theorem registry_model_observed_success {env : Env} {c : Call} {ix : Ix}
    {s post : State} (h : ModelObserved env c ix s (.ok ()) post) :
    step env s c ix = .ok post := by
  unfold ModelObserved at h
  cases he : step env s c ix with
  | error e => simp [he] at h
  | ok next =>
    have hp : post = next := (by simpa [he] using h : post = next)
    rw [hp]

theorem registry_model_observed_error {env : Env} {c : Call} {ix : Ix}
    {s post : State} {e : Err} (h : ModelObserved env c ix s (.error e) post) :
    step env s c ix = .error e ∧ post = s := by
  unfold ModelObserved at h
  cases he : step env s c ix with
  | ok next => simp [he] at h
  | error err =>
    have hh : err = e ∧ post = s := by
      have hx : e = err ∧ post = s := by simpa [he] using h
      exact ⟨hx.1.symm, hx.2⟩
    exact ⟨congrArg Except.error hh.1, hh.2⟩

end PqRegistry
