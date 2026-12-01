"""Sphinx settings of TyPy's internal engineering documents, which are not published."""

project = "TyPy engineering documents"
author = "TyPy contributors"
copyright = "2026, TyPy contributors"
release = "0.3.0-rc.2"

extensions: list[str] = []
exclude_patterns = ["_build"]
nitpicky = True
html_theme = "furo"
html_title = "TyPy engineering documents"
html_show_sourcelink = False
html_theme_options = {
    "announcement": "Internal: engineering documents for TyPy contributors, not published.",
}
