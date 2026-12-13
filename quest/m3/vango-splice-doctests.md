# [M] Splice libraries whose doctests vango test runs

## Goal

`vango test` splices a body-only edit of a workspace library whose doctests it runs, as `vango build` does, instead of rebuilding everything that depends on the library. Today every library whose doctests are on (Cargo's default, and every moq crate's) refuses the splice in `vango test` with "its doctests compile against it".

## Plan

Found in [kixel-ai/rust2#1753](https://github.com/kixel-ai/rust2/pull/1753): a spliced library hands its dependents its outputs as they last built, which is right for code already linked into a binary but wrong for doctests, which `rustdoc --test` compiles and runs against the library's rlib after the edit.

- Keep the rlib and rmeta of the splice's compile, which `splice::attempt` now discards once it has the changed objects, beside the baseline under the layout's `.vango-splice/`, and give the spliced `Built` that path for doctest units only.
- Compile each doctest unit of a spliced library against that rlib. Refuse the splice, as now, only when another crate the doctests link also depends on the library (a dev-dependency that does), since it was compiled against the baseline and rustc would refuse the pair (E0460).
- Test with the splice test workspace's doctests on: a body edit splices, its doctests run the edited code and pass or fail as a full rebuild's do, and the unified test binary runs the edit.

## Hosts

- linux - ELF splicing
