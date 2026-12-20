# Sutom terms

| Term | Meaning |
| --- | --- |
| Day index | The puzzle number derived from local midnights. Day zero is 1 January 2024. |
| Answer, `solution` in a save | The word the player must find. The answer pool cycles in a fixed order. |
| Guess list | The larger dictionary of words the player can submit. It includes every answer. |
| Draft, `currentGuess` in a save | The editable row. Its initial is locked. The player can enter dots as temporary placeholders. |
| Attempt, `essai` | A submitted guess that passed the dictionary check. An incomplete or unknown word costs no attempt. |
| Hint, `indice` | A previously correct letter shown in the active row. The player still types it unless it is the initial. |
| Reveal | The interval between saving a scored guess and updating the keyboard, hints and attempt counter. |
| Streak, `série` | The run of wins on consecutive day indices. A loss resets it. A win after a gap starts a new streak. |
