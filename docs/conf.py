"""Sphinx settings of the published TyPy documentation."""

project = "TyPy"
author = "TyPy contributors"
copyright = "2026, TyPy contributors"
version = "0.1"
release = "0.1.0"

extensions: list[str] = []
# The engineering documents are a project of their own and are not published.
exclude_patterns = ["internal", "requirements.in"]
nitpicky = True
highlight_language = "rust"

html_theme = "furo"
html_title = f"TyPy {release}"
html_show_sourcelink = False
