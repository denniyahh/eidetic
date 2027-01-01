const WORKFLOW: &str = include_str!("../../.github/workflows/property-tests.yml");
const STEP: &str = "      - name: Run Phase 10 selections\n";

pub(crate) fn workflow_script() -> String {
    WORKFLOW
        .split_once(STEP)
        .expect("workflow must include the independent Phase 10 selections step")
        .1
        .split_once("        run: |\n")
        .expect("Phase 10 selections must use a shell run block")
        .1
        .lines()
        .map_while(|line| line.strip_prefix("          "))
        .collect::<Vec<_>>()
        .join("\n")
}
