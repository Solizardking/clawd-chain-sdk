import PqRegistry.Serialization
import PqRegistry.Theorems

/-!
A model-level representation boundary. This does not execute Rust, interpret
sBPF, or assert correspondence with Solana account memory. The byte image is
indexed by model owner; actual address, ownership, runtime and CPI relations
must be established separately.
-/

namespace PqRegistry

def RecordImage (s : State) (a : Bytes) : Option Bytes :=
  (s.records a).map encode

def ImageRead (s : State) (a : Bytes) : Option Record :=
  (RecordImage s a).bind decode

theorem image_read_roundtrip (s : State) (a : Bytes)
    (hWF : ∀ r, s.records a = some r → r.WF) :
    ImageRead s a = s.records a := by
  cases h : s.records a with
  | none => simp [ImageRead, RecordImage, h]
  | some r => simp [ImageRead, RecordImage, h, decode_encode (hWF r h)]

theorem image_record_length (s : State) (a : Bytes) (r : Record)
    (h : s.records a = some r) (hWF : r.WF) :
    RecordImage s a = some (encode r) ∧ (encode r).length = RECORD_LEN := by
  exact ⟨by simp [RecordImage, h], encode_length hWF⟩

theorem image_read_canonical (b : Bytes) (r : Record) (h : decode b = some r) :
    r.WF ∧ encode r = b :=
  ⟨decode_wf h, encode_decode h⟩

theorem image_step_frame {env : Env} {s s' : State} {c : Call} {ix : Ix}
    (h : step env s c ix = .ok s') {a : Bytes} (ha : a ≠ c.authority) :
    RecordImage s' a = RecordImage s a := by
  unfold RecordImage
  rw [step_frame_records h ha]


/-- Every stored model record fits the canonical record representation. -/
def RecordsWF (s : State) : Prop :=
  ∀ a r, s.records a = some r → r.WF

/-- Explicit widths expected of decoded instructions. Not a theorem about
    the Rust decoder; establishing that connection remains separate. -/
def InstructionWidths (ix : Ix) : Prop :=
  match ix with
  | .register com sch | .replace com sch =>
    com.length = 32 ∧ ∀ x ∈ sch, x < 2 ^ 16
  | .remove => True

theorem image_register_wf {env : Env} {s s' : State} {c : Call}
    {com : Bytes} {sch : List Nat}
    (h : step env s c (.register com sch) = .ok s')
    (ha : c.authority.length = 32) (hc : com.length = 32)
    (hs : ∀ x ∈ sch, x < 2 ^ 16)
    (hd : env.rentMin RECORD_LEN < 2 ^ 64)
    (ht : env.slot < 2 ^ 64) :
    ∀ r, s'.records c.authority = some r → r.WF := by
  intro r hr
  have hv := (stepRegister_ok (step_ok_dispatch h)).2.2.2.1
  have hv' : validSchemes sch = true := by
    unfold validSchemes
    rw [hv] <;> rfl
  rw [register_creates h] at hr
  cases hr
  exact ⟨ha, hc, hv', hs, hd, ht, ht⟩

theorem image_replace_wf {env : Env} {s s' : State} {c : Call}
    {com : Bytes} {sch : List Nat}
    (h : step env s c (.replace com sch) = .ok s')
    (hWF : RecordsWF s) (hc : com.length = 32)
    (hs : ∀ x ∈ sch, x < 2 ^ 16) (ht : env.slot < 2 ^ 64) :
    ∀ r, s'.records c.authority = some r → r.WF := by
  intro r hr
  obtain ⟨_, _, _, hv, _⟩ := stepReplace_ok (step_ok_dispatch h)
  have hv' : validSchemes sch = true := by
    unfold validSchemes
    rw [hv] <;> rfl
  obtain ⟨old, new, hOld, hNew, hAuthority, hDeposit, hRegistered,
    hUpdated, hCommit, hSchemes, _⟩ := replace_preserves h
  obtain ⟨ha, _, _, _, hd, hreg, _⟩ := hWF c.authority old hOld
  have he : new = r := Option.some.inj (hNew.symm.trans hr)
  subst r
  exact ⟨by rw [hAuthority]; exact ha,
    by rw [hCommit]; exact hc,
    by rw [hSchemes]; exact hv',
    by rw [hSchemes]; exact hs,
    by rw [hDeposit]; exact hd,
    by rw [hRegistered]; exact hreg,
    by rw [hUpdated]; exact ht⟩

theorem image_step_preserves_wf {env : Env} {s s' : State} {c : Call} {ix : Ix}
    (h : step env s c ix = .ok s') (hWF : RecordsWF s)
    (hWidths : InstructionWidths ix)
    (ha : c.authority.length = 32)
    (hd : env.rentMin RECORD_LEN < 2 ^ 64) (ht : env.slot < 2 ^ 64) :
    RecordsWF s' := by
  intro a r hr
  by_cases he : a = c.authority
  · subst a
    cases ix with
    | register com sch =>
      exact image_register_wf h ha hWidths.1 hWidths.2 hd ht r hr
    | replace com sch =>
      exact image_replace_wf h hWF hWidths.1 hWidths.2 ht r hr
    | remove =>
      rw [remove_deletes h] at hr
      contradiction
  · rw [step_frame_records h he] at hr
    exact hWF a r hr

theorem image_step_readback {env : Env} {s s' : State} {c : Call} {ix : Ix}
    (h : step env s c ix = .ok s') (hWF : RecordsWF s)
    (hWidths : InstructionWidths ix)
    (ha : c.authority.length = 32)
    (hd : env.rentMin RECORD_LEN < 2 ^ 64) (ht : env.slot < 2 ^ 64)
    (a : Bytes) : ImageRead s' a = s'.records a :=
  image_read_roundtrip s' a (image_step_preserves_wf h hWF hWidths ha hd ht a)

end PqRegistry
