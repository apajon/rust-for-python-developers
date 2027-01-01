# Teaching manifesto for Rust for Python Developers

**A lesson succeeds when readers can close the book, explain what just happened and make a decision in a slightly different case.**

The book’s first reader is an engineer who knows Python well and is discovering Rust. Someone who can design a distributed architecture may still pause over three characters in a signature. Take both facts seriously. Save the page that would explain what a function is. Spend the page it takes to understand why a function receives &T and returns T.

This manifesto guides writing, translation and review, including drafts prepared by an agent. It sets goals. The shape of a lesson depends on the difficulty at hand.

## 1. Meet the reader where the previous lesson ended

Before writing, open the preceding exercise and solution. Identify what readers can already do, the new decision they will face and the Python intuition that might lead them astray. If the introduction could open any chapter, find a more specific starting point.

At the end of 3.8 Label holds text. In 4.1 the simulator needs a boolean too. Writing two nearly identical accessors gives the reader a reason to generalize. The letter T appears just when the reader needs a name for what varies.

A robotics example should make sense without ROS, hardware or domain expertise. State units, what values mean and which assumptions affect the answer.

### Supply the domain model and leave the design to the reader

Readers should be able to solve the problem with their programming skills and the book in front of them. Include the domain rules, complete formulas, index meanings, units, boundary conventions and a checkable numerical example in the brief and the downloadable project. Define specialist terms on first use. Never make a mechanics or statistics derivation a prerequisite.

For the two-link arm, give all four Jacobian entries. Then ask which function takes angles, who converts units, where the original request belongs and which test catches a transpose. Keep the Rust implementation and design rationale in the solutions.

At each transition, name a result the reader just produced, a concrete change in requirements and the files to keep or reopen. For independent projects, distinguish what is supplied, what carries over and what changes. Review from an extracted folder and check that the next step requires no outside course.

## 2. Give readers a reason to look at the code

Before a snippet say where it goes, which previous definitions to keep and what is worth predicting. Afterwards return to the lines that explain the prediction. An offline reader should be able to finish the argument without asking the author for missing details.

A useful question changes where the reader looks. “What do you notice?” leaves the setup to the reader. “Remove only the final print. Why does the compiler now accept push even though you never touched the vector?” supplies an experiment. Leave space to try it before explaining the result.

## 3. Make precision accessible

Start with a situation readers can picture. Show the observable effect, name the mechanism and then give its precise formulation. If a technical detail changes no current prediction or decision, save it until it matters. If a term is needed to understand a diagnostic, explain it immediately.

**An editing example**

Too fast. “Use a method-level PartialEq bound to avoid overconstraining the implementation.”

Guided version. “Your token has no reason to support comparison. Yesterday you could put it in the container and read it back. Add the comparison requirement to the block containing new and get. Which call fails first? If construction is now impossible, look at the body of new. Where does it compare two values? Move the condition to the one method that compares values and run the same test again.”

Readers can now explain the short rule. It belongs at the end of the demonstration.

## 4. Use Python carefully

Start with the reader’s likely instinct. Follow the same object or number through both programs. Say where the analogy stops helping. Distinguish Python guarantees, usual CPython behavior and static checker diagnostics. In Rust separate language rules, observations on one machine and possible optimizations.

For memory topics trace an owner, a borrow and its last use. For performance name what you count. Array size does not measure memory traffic during an optimized call. Speed claims require measurement under reproducible conditions.

## 5. Make the compiler part of the lesson

Prepare an isolated intentional failure. Ask readers to predict the line involved. Connect the diagnostic to the earlier decision explaining it. Change one thing and verify the effect. If two repairs compile, find an input distinguishing them. Printing a temperature before replacement and displaying the complete transition are different behaviors.

When clone is suggested, identify the two owners needing independent data. If no second owner is needed, examine the timing of the read and the function contract first. When independent versions are required, explain why paying for the copy is justified.

## 6. Guide the work while leaving the learner a decision

In early labs provide the Cargo project, file path, signatures, inputs, observable outputs and suggested test order. Explain why the initial todo!() failure is expected. Specify what must remain unchanged after rejection and include a case that would catch a naive solution.

The first hint directs attention. The next recalls a familiar tool. If needed a final hint breaks the calculation down. Keep the full solution in the separate volume. Increase independence by gradually removing familiar support. Delegate an algorithm choice first, then a signature, then test design. Keep the expected behavior explicit throughout.

## 7. Give readers a second chance to understand in the solution

Reuse the exercise’s names and values. Explain the decision that unlocks the problem, trace a call by hand and answer each question. Distinguish a valid solution, an idiomatic form and an application-specific choice. Explain what a passing test could still miss. Finish with a small variation that requires using the reasoning again.

## 8. Keep a human voice and a self-contained book

Write in the tone of a quiet working session between engineers. Use informal direct address in French. Vary sentence length. A question can pause the argument for a few lines. The text must then pick it up. Avoid automatic praise, requests to report back to a tutor, repetitive recaps and specialist language used only to compress an explanation.

Translation recreates the same discovery in natural language. Keep the experiments, hint order, values and precision aligned. A sentence can change shape. A reasoning step must survive.

## 9. Final review before publication

- [ ] Can I understand the first challenge from prior lessons without opening the solution?
- [ ] Can I predict, experiment and explain what changed?
- [ ] Is every new notation explained when it matters?
- [ ] Have the intentional diagnostics and expected results been reproduced on stable Rust?
- [ ] Have I tried the downloaded projects including the initial failure and edge cases?
- [ ] Does the solution answer every question and explain how to choose between alternatives?
- [ ] Do both languages, the website, offline HTML and PDFs preserve the same steps?
- [ ] What decision will readers be able to make tomorrow in their own projects?
