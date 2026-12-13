use harness_core::{
    config::Config,
    skills::{discover_skills, render_skills_prompt},
};

#[test]
fn game_profile_and_skills_work_on_first_launch() {
    let cfg = Config::default();
    assert_eq!(cfg.profiles[0].name, "Game Dev");
    assert_eq!(cfg.theme.slug(), "turbo");
    assert!(!cfg.effective_permission().auto_approve());
    let skills = discover_skills(None);
    assert!(
        skills
            .iter()
            .filter(|s| s.scope.label() == "Game Dev")
            .count()
            >= 24
    );
    for id in [
        "game-prototype",
        "level-design",
        "game-playtest",
        "game-performance-capture",
    ] {
        let skill = skills.iter().find(|s| s.id == id).unwrap();
        assert!(!skill.description.is_empty() && skill.body.len() > 240);
        let prompt = render_skills_prompt(&skills, &[], &[], id);
        assert!(prompt.contains(&format!("### Skill: {id} (")));
        assert!(!render_skills_prompt(&skills, &[], &[id.into()], id).contains(&skill.body));
    }
}
