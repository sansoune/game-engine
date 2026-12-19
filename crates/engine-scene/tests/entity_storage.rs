use engine_scene::Scene;

#[test]
    fn creates_entities_with_unique_ids() {
        let mut scene = Scene::new();

        let a = scene.create_entity().unwrap();
        let b = scene.create_entity().unwrap();

        let id_a = scene.entity_id(a).unwrap();
        let id_b = scene.entity_id(b).unwrap();

        assert_ne!(id_a, id_b);
        assert_eq!(scene.len(), 2);
    }

    #[test]
    fn finds_entities_by_persistent_id() {
        let mut scene = Scene::new();

        let handle = scene.create_entity().unwrap();
        let id = scene.entity_id(handle).unwrap();

        assert_eq!(scene.find_entity(id), Some(handle));
    }

    #[test]
    fn destroyed_handles_become_invalid() {
        let mut scene = Scene::new();

        let handle = scene.create_entity().unwrap();
        let id = scene.entity_id(handle).unwrap();

        assert!(scene.destroy_entity(id).is_ok());
        assert!(!scene.contains(handle));
        assert_eq!(scene.entity_id(handle), None);
    }

    #[test]
    fn reused_slots_get_new_generations() {
        let mut scene = Scene::new();

        let first = scene.create_entity().unwrap();
        let first_id = scene.entity_id(first).unwrap();

        assert!(scene.destroy_entity(first_id).is_ok());

        let second = scene.create_entity().unwrap();
        let second_id = scene.entity_id(second).unwrap();

        // The slot is reused.
        assert_eq!(first.index(), second.index());

        // But its runtime handle is different.
        assert_ne!(first.generation(), second.generation());
        assert_ne!(first, second);

        // Its persistent identity is also different.
        assert_ne!(first_id, second_id);

        // The old handle must never resolve to the new entity.
        assert_eq!(scene.entity_id(first), None);
        assert_eq!(scene.entity_id(second), Some(second_id));
    }

    #[test]
    fn cannot_destroy_an_entity_twice() {
        let mut scene = Scene::new();

        let handle = scene.create_entity().unwrap();
        let id = scene.entity_id(handle).unwrap();

        assert!(scene.destroy_entity(id).is_ok());
        assert!(scene.destroy_entity(id).is_err());

        assert!(scene.is_empty());
    }

    #[test]
    fn iteration_only_returns_living_entities() {
        let mut scene = Scene::new();

        let a = scene.create_entity().unwrap();
        let b = scene.create_entity().unwrap();
        let c = scene.create_entity().unwrap();

        scene.destroy_entity(scene.entity_id(b).unwrap()).unwrap();

        let entities: Vec<_> = scene.entities().collect();

        assert_eq!(entities.len(), 2);
        assert!(entities.iter().any(|(handle, _)| *handle == a));
        assert!(entities.iter().any(|(handle, _)| *handle == c));
    }