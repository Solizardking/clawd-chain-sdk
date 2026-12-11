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

end PqRegistry
