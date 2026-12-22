-- A verified snapshot is an ordered map of paths to fingerprints.
-- Abstract its lookup at the shared principles path. Hashing and storage are outside this model.
abbrev Snapshot := String → Option String

def clean (verified current : Snapshot) : Prop := verified = current

theorem globalDrift (verified current : Snapshot) (policy : String)
    (changed : verified policy ≠ current policy) : ¬ clean verified current := by
  intro same
  exact changed (congrFun same policy)

theorem restored (verified current : Snapshot)
    (restoredAll : ∀ path, verified path = current path) : clean verified current :=
  funext restoredAll
