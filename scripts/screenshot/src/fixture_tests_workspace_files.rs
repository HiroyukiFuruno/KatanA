    #[test]
    fn fixture_files_reject_escaping_names_before_writing() -> Result<()> {
        let root = tempfile::tempdir()?;
        let workspace = root.path().join("workspace");
        std::fs::create_dir(&workspace)?;
        let absolute = root.path().join("escaped.txt");
        for name in [
            "",
            "../escaped.txt",
            "nested/../../escaped.txt",
            "C:\\escaped.txt",
            "nested\\..\\escaped.txt",
            "name:stream",
            absolute.to_str().context("UTF-8 temporary path")?,
        ] {
            let file = WorkspaceFile::Text {
                name: name.to_owned(),
                content: "must not escape".to_owned(),
            };
            assert!(
                write_workspace_file(&file, &workspace).is_err(),
                "accepted {name:?}"
            );
            assert!(!absolute.exists());
        }
        assert!(std::fs::read_dir(&workspace)?.next().is_none());
        Ok(())
    }

    #[cfg(unix)]

    #[test]
    fn fixture_files_reject_symlink_destinations() -> Result<()> {
        let root = tempfile::tempdir()?;
        let workspace = root.path().join("workspace");
        let outside = root.path().join("outside");
        std::fs::create_dir(&workspace)?;
        std::fs::create_dir(&outside)?;
        let protected = outside.join("protected.txt");
        std::fs::write(&protected, "unchanged")?;
        std::os::unix::fs::symlink(&outside, workspace.join("linked"))?;
        std::os::unix::fs::symlink(&protected, workspace.join("leaf.txt"))?;
        for name in ["linked/protected.txt", "leaf.txt"] {
            let file = WorkspaceFile::Text {
                name: name.to_owned(),
                content: "overwrite".to_owned(),
            };
            assert!(write_workspace_file(&file, &workspace).is_err());
            assert_eq!(std::fs::read_to_string(&protected)?, "unchanged");
        }
        Ok(())
    }


    #[test]
    fn fixture_files_preserve_nested_text_and_copy() -> Result<()> {
        let root = tempfile::tempdir()?;
        let workspace = root.path().join("workspace");
        std::fs::create_dir(&workspace)?;
        let source = root.path().join("source.txt");
        std::fs::write(&source, "copied")?;
        let files = [
            WorkspaceFile::Text {
                name: "nested/text.txt".to_owned(),
                content: "text".to_owned(),
            },
            WorkspaceFile::Copy {
                name: "nested/copy.txt".to_owned(),
                source: source.to_str().context("UTF-8 temporary path")?.to_owned(),
            },
        ];
        for file in &files {
            write_workspace_file(file, &workspace)?;
        }
        assert_eq!(
            std::fs::read_to_string(workspace.join("nested/text.txt"))?,
            "text"
        );
        assert_eq!(
            std::fs::read_to_string(workspace.join("nested/copy.txt"))?,
            "copied"
        );
        Ok(())
    }
