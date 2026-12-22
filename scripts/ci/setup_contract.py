def setup_source(repository):
    return "\n".join(
        (repository / "scripts/setup" / name).read_text(encoding="utf-8")
        for name in (
            "setup.sh",
            "setup_helpers.sh",
            "setup_install_core.sh",
            "setup_install_dev_tools.sh",
            "setup_optional_tools.sh",
        )
    )
