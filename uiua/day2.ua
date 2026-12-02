┌─╴Day₂ ≁ Input Part₁ Part₂ Sample
  Input  ← ≡(⋉"roygbv")▽ ⊸≠@\n &fras "../inputs/actual/day2.txt"
  Sample ← ≡(⋉"roygbv")▽ ⊸≠@\n &fras "../inputs/samples/day26.txt"
  # Output ? InputArray
  Part₁ ← ∧(
    ⊸(
      -₁
      ˜-
      ◿₆
      +₁
    )
    +
  ) ⊙(0)
  # Output ? InputArray
  Part₂ ← -⊃(
    ⊣⍆
  )(
    ⧻
    ×₆
  )
└─╴

┌─╴test
  ˙⍤ (⊃(1|&p $"Part 1 Sample: _") Part₁ Sample)
  ˙⍤ (⊃(1|&p $"Part 2 Sample: _") Part₂ Sample)
  ˙⍤ (⊃(1|&p $"Part 1 Actual: _") Part₁ Input)
  ˙⍤ (⊃(1|&p $"Part 2 Actual: _") Part₂ Input)
└─╴
