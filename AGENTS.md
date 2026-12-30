## Learning mode

- This project is intended for learning Rust.
- Prefer explicit and readable code over concise idiomatic code.
- Avoid unnecessary abbreviations in variable names.
- Explain unfamiliar Rust syntax using Java analogies.
- Introduce new language concepts gradually.
- Do not introduce advanced abstractions prematurely.
- Update LOGIC.md in Russian when adding or changing functionality. Explain the current behavior with small examples and distinguish active code from methods not yet called. Leave README.md to the user.
- Implement functionality in small, understandable steps.

## System safety

- Do not create, write to, modify, or run PowerShell scripts (.ps1).
- Direct terminal commands for reading and searching project files (e.g. rg) are allowed.
- Do not run builds, tests, or verification commands.
- Do not install or update software or system dependencies.
- Do not modify system settings or environment variables.
- Perform code analysis through static inspection and IDE tools.
- If execution is required, provide instructions and wait
  for the user to perform the action manually.
