//! Check the declared Decorator structure against the repository's real skill sources.

use super::{SKILLS, generate, read_text, split_skill};
use std::{collections::HashSet, path::Path};

const REPOSITORY: &str = env!("CARGO_MANIFEST_DIR");

#[test]
fn public_names_match_their_templates_and_installation_paths() {
    for skill in &SKILLS {
        let path = Path::new(REPOSITORY).join(skill.template);
        let template = read_text(&path).unwrap();
        let (header, _) = split_skill(&template, &path).unwrap();
        let name = header
            .lines()
            .find_map(|line| line.strip_prefix("name: "))
            .expect("a public template needs a name");
        assert_eq!(
            skill.template,
            format!("skills/templates/{name}.template.md")
        );
        assert_eq!(skill.output, format!("skills/{name}/SKILL.md"));
    }
}

#[test]
fn generated_cores_precede_consumers_and_each_output_has_one_owner() {
    let outputs: HashSet<_> = SKILLS.iter().map(|skill| skill.output).collect();
    let mut ready = HashSet::new();
    for skill in &SKILLS {
        if outputs.contains(skill.core) {
            assert!(
                ready.contains(skill.core),
                "{} must precede {}",
                skill.core,
                skill.output
            );
        }
        assert!(
            ready.insert(skill.output),
            "duplicate output {}",
            skill.output
        );
    }
}

#[test]
fn each_decorator_uses_its_core_and_layers_once() {
    let root = Path::new(REPOSITORY);
    for skill in &SKILLS {
        let path = root.join(skill.core);
        let core = read_text(&path).unwrap();
        let (_, rules) = split_skill(&core, &path).unwrap();
        let generated = generate(root, skill).unwrap();
        assert_eq!(generated.matches(rules).count(), 1, "{}", skill.output);

        let mut layers = HashSet::from([skill.template]);
        for layer in skill.layers {
            assert!(layers.insert(layer), "repeated {layer} in {}", skill.output);
        }
    }
}
