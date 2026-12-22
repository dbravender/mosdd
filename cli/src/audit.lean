import Lean.Util.CollectAxioms
import Lean.Elab.Command
import SddCandidate

run_elab
  let env ← Lean.getEnv
  for id in __IDS__ do
    let name := Lean.Name.mkSimple id
    let some (.thmInfo _) := env.find? name | throwError "expected theorem {name}"
    let some idx := env.getModuleIdxFor? name | throwError "missing module for {name}"
    unless env.header.moduleNames[idx.toNat]! == `SddCandidate do
      throwError "{name} must be declared in the selected proof file"
    for ax in ← Lean.collectAxioms name do
      unless [`propext, `Classical.choice, `Quot.sound].contains ax do
        throwError "{name} uses unsupported axiom {ax}"
