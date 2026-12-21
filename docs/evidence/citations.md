# Primary References and Citations

This file records the primary peer-reviewed literature and benchmark references grounding `smcts`.

## Automata, Truth Maintenance, SAT, and MCSat

1. Kaminski, M., and Francez, N. (1994). *Finite-Memory Automata*. Theoretical Computer Science, 134(2), 329–363.
2. Neven, F., Schwentick, T., and Vianu, V. (2004). *Finite State Machines for Strings Over Infinite Alphabets*. ACM Transactions on Computational Logic, 5(3), 403–435.
3. Finkel, A., and Schnoebelen, P. (2001). *Well-Structured Transition Systems Everywhere!* Theoretical Computer Science, 256(1–2), 63–92.
4. Nieuwenhuis, R., Oliveras, A., and Tinelli, C. (2006). *Solving SAT and SAT Modulo Theories: From an Abstract Davis–Putnam–Logemann–Loveland Procedure to DPLL(T)*. Journal of the ACM, 53(6), 937–977.
5. Blanchette, J. C., Fleury, M., Lammich, P., and Weidenbach, C. (2018). *A Verified SAT Solver Framework with Learn, Forget, Restart, and Incrementality*. Journal of Automated Reasoning, 61, 333–365.
6. de Moura, L., and Jovanović, D. (2013). *A Model-Constructing Satisfiability Calculus*. VMCAI 2013 (and Jovanović and de Moura, IJCAR 2012, NLSAT).
<!-- vale off -->
7. Zhang, L., Madigan, C. F., Moskewicz, M. W., and Malik, S. (2001). *Efficient Conflict Driven Learning in a Boolean Satisfiability Solver*. ICCAD 2001.
8. Audemard, G., and Simon, L. (2009). *Predicting Learnt Clauses Quality in Modern SAT Solvers* (Literal Block Distance). IJCAI 2009.
9. Möhle, S., and Biere, A. (2019). *Backing Backtracking* (Chronological CDCL invariant). SAT 2019 (building on Nadel and Ryvchin, SAT 2018).
10. Pipatsrisawat, K., and Darwiche, A. (2007). *A Lightweight Component Caching Scheme for Satisfiability Solvers* (Phase Saving). SAT 2007.
<!-- vale on -->
11. Krüger, M., Lorenz, J., and Wörz, F. (2022). *Why CDCL Solvers Need to Forget Learned Clauses*. PLOS ONE, 17(8), e0272967.
12. de Kleer, J. (1986). *An Assumption-Based TMS*. Artificial Intelligence, 28(2), 127–162 (and Doyle, J., 1979, JTMS).
13. Ohrimenko, O., Stuckey, P. J., and Codish, M. (2009). *Propagation via Lazy Clause Generation*. Constraints, 14, 357–391.
14. Haas, A. R. (1987). *The Case for Domain-Specific Frame Axioms*. In *The Frame Problem in Artificial Intelligence*, Morgan Kaufmann; and Schubert, L. K. (1990), *Monotonic Solution of the Frame Problem in the Situation Calculus*.

## Lattice Concurrency, CEGAR, Energy Grounding, and Conformal Safety

15. Kuper, L., and Newton, R. R. (2013). *LVars: Lattice-Based Data Structures for Deterministic Parallelism*. FHPC 2013 (and LVish, POPL 2014).
16. Hellerstein, J. M., and Alvaro, P. (2020). *Keeping CALM: When Distributed Consistency Is Easy*. Communications of the ACM, 63(9), 72–81.
17. Dantam, N. T., Kingston, Z. K., Chaudhuri, S., and Kavraki, L. E. (2016/2018). *Incremental Task and Motion Planning: A Constraint-Based Approach*. RSS 2016 / IJRR 2018.
18. Clarke, E., Grumberg, O., Jha, S., Lu, Y., and Veith, H. (2003). *Counterexample-Guided Abstraction Refinement for Symbolic Model Checking*. Journal of the ACM, 50(5), 752–794 (and Alur, Dang, and Ivančić, 2003/2006, Hybrid CEGAR).
19. Du, Y., Li, S., and Mordatch, I. (2020). *Compositional Visual Generation and Inference with Energy-Based Models*. NeurIPS 2020.
20. Lindemann, L., Cleaveland, M., Shim, G., and Pappas, G. J. (2023). *Safe Planning in Dynamic Environments Using Conformal Prediction*. IEEE Robotics and Automation Letters, 8(8), 5116–5123.
21. Silver, T., et al. (2023). *Learning Neuro-Symbolic Skills for Bilevel Planning*. CoRL 2023 (PMLR 205).

## JEPA Planning Limits and Phase 0 Testbeds

22. LeCun, Y. (2022). *A Path Towards Autonomous Machine Intelligence*. OpenReview.
23. Assran, M., et al. (2025). *V-JEPA 2: Self-Supervised Video Models Enable Understanding, Prediction and Planning*. arXiv:2506.09985.
24. Alrasheed, A., Azam, S., and Akhtar, N. (2026). *The Planning Limits of Latent World Models*. arXiv:2609.39235.
25. Bhamidipaty, A., Whitammer, J., Abel, D., Kochenderfer, M. J., and Ramamoorthy, S. (2026). *Imperfect World Models are Exploitable*. NeurIPS 2026 (arXiv:2605.15960).
26. Rao, S., Zhang, Y., Balestriero, R., LeCun, Y., and Loianno, G. (2026). *SkyJEPA: Learning Long-Horizon World Models for Zero-Shot Sim-to-Real*. arXiv:2606.23444.
27. Zhang, Y., Terver, B., Rabbat, M., LeCun, Y., and Balestriero, R. (2026). *H-JEPA: End-to-End Learning of Hierarchical World Models*. arXiv:2610.06805.
28. Pagliardini, M., et al. (2024/2026). *BALROG: Benchmarking Agentic LLM and VLM Reasoning On Games* (Crafter suite). Available at https://balrogai.com/ and https://epoch.ai/benchmarks/balrog.
