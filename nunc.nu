let nunc_bin = ("target/release/nunc" | path expand)

load-env {
  PROMPT_INDICATOR: "",
  PROMPT_INDICATOR_VI_INSERT: "",
  PROMPT_INDICATOR_VI_NORMAL: "",

  PROMPT_COMMAND: {|| (^$nunc_bin)},
}
