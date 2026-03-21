# AIiX Git Workflow and Branch Strategy

## Branch Structure

### Main Branches
- **`master`** - Stable production code
  - Always deployable
  - Contains tagged releases
  - Protected branch (no direct pushes)

### Development Branches
- **`develop`** - Integration branch for features
  - Where feature branches are merged
  - Pre-release testing happens here

### Feature Branches
- **`feature/*`** - New features or major enhancements
  - Format: `feature/description` (e.g., `feature/network-driver`)
  - Created from `develop`
  - Merged back to `develop` when complete

### Fix Branches  
- **`fix/*`** - Bug fixes
  - Format: `fix/issue-description` (e.g., `fix/serial-port-hang`)
  - Created from `master` for hotfixes, or `develop` for regular fixes
  - Merged to both `master` and `develop`

### Release Branches
- **`release/*`** - Release preparation
  - Format: `release/vX.Y.Z` (e.g., `release/v1.1.0`)
  - Created from `develop`
  - Only bug fixes allowed (no new features)
  - Merged to `master` and `develop` when ready

## Workflow Rules

### 1. Starting New Work
```bash
# For new features
git checkout develop
git pull origin develop
git checkout -b feature/your-feature-name

# For bug fixes
git checkout master  # or develop for non-critical fixes
git pull origin master
git checkout -b fix/issue-description
```

### 2. Committing Changes
- Write clear, descriptive commit messages
- Reference issue numbers if applicable
- Keep commits focused and atomic
- Test before committing

### 3. Branch Naming Convention
```
type/description
```
Types:
- `feature/` - New functionality
- `fix/` - Bug fixes  
- `release/` - Release preparation
- `hotfix/` - Critical production fixes
- `docs/` - Documentation changes
- `test/` - Test-related changes

### 4. Merging Back
```bash
# Update your branch
git checkout your-branch
git pull origin develop

# Merge to develop
git checkout develop
git merge --no-ff your-branch
git push origin develop

# Delete the feature branch
git branch -d your-branch
```

### 5. Release Process
1. Create release branch from `develop`
2. Update version numbers, changelog
3. Test thoroughly
4. Merge to `master` and tag the release
5. Merge back to `develop`

## Example: Working on a New Milestone

### Starting Milestone 1.0.7 (Stability Improvements)
```bash
# Start from develop branch
git checkout develop
git pull origin develop

# Create feature branch
git checkout -b feature/network-support

# Work on network implementation...
# Commit changes
git add .
git commit -m "Add network driver framework"

# When complete, merge back
git checkout develop
git merge --no-ff feature/network-support
git push origin develop
git branch -d feature/network-support
```

### Hotfix Example (Critical Bug)
```bash
# Start from master
git checkout master
git pull origin master

# Create hotfix branch
git checkout -b hotfix/serial-crash

# Fix the issue
git add .
git commit -m "Fix serial port crash on invalid input"

# Merge to master and develop
git checkout master
git merge --no-ff hotfix/serial-crash
git tag -a v1.0.7.1 -m "Hotfix: Stability improvements"

git checkout develop
git merge --no-ff hotfix/serial-crash

# Push changes
git push origin master --tags
git push origin develop

# Clean up
git branch -d hotfix/serial-crash
```

## Current Branch Status

### Active Branches
- **`master`** - v1.0.7 (Stability improvements with complete GNU coreutils)
- **`fix-serial-doom-removal`** - Current work: Serial port fixes and doom module removal

### Next Steps
1. Test serial port fixes in `fix-serial-doom-removal` branch
2. Merge to `master` when verified
3. Create `develop` branch for ongoing development
4. Start `feature/` branches for next milestones

## Best Practices

1. **Never push directly to `master`** - Use pull requests or merge from release branches
2. **Keep branches short-lived** - Merge within days, not weeks
3. **Write meaningful commit messages** - Use imperative mood: "Add feature" not "Added feature"
4. **Test before merging** - Ensure code builds and passes tests
5. **Update documentation** - Keep README and docs current with changes
6. **Use tags for releases** - Tag every release in `master`

## Useful Commands

```bash
# View branch structure
git log --oneline --graph --all

# Check what's changed
git diff develop..feature/your-feature

# Clean up merged branches
git branch --merged | grep -v "\*" | xargs -n 1 git branch -d

# Stash changes temporarily
git stash
git stash pop

# View commit history
git log --pretty=format:"%h %ad | %s%d [%an]" --date=short
```