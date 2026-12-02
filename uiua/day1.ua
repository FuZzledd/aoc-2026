┌─╴Day₁ ≁ Input Part₁ Part₂ Sample
  Input  ← ⋕⊜□ ⊸≠@\n &fras "../inputs/actual/day1.txt"
  Sample ← ⋕⊜□ ⊸≠@\n &fras "../inputs/samples/day1.txt"
  # Output ? InputArray
  Part₁ ← /×≡⊣ ↙3⊏⊸⍖⍉↻1⊟⊕⊃⊢ ⧻ ⊸⊛
  # Output ? InputArray
  Part₂ ← /×≡⊣ ↙3⍆⍉↻1⊟⊕⊃⊢ ⧻ ⊸⊛
└─╴

┌─╴test
  ˙⍤ (⊃(= 186276|&p $"Part 1 Sample: _") Part₁ Sample)
  ˙⍤ (⊃(= 193050|&p $"Part 2 Sample: _") Part₂ Sample)
  ˙⍤ (⊃(1|&p $"Part 1 Actual: _") Part₁ Input)
  ˙⍤ (⊃(1|&p $"Part 2 Actual: _") Part₂ Input)
└─╴
