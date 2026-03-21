#!/bin/bash
# Git helper scripts for AIiX development

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Print colored message
print_color() {
    echo -e "${1}${2}${NC}"
}

# Start a new feature branch
start_feature() {
    if [ -z "$1" ]; then
        print_color $RED "Usage: $0 start-feature <feature-name>"
        exit 1
    fi
    
    print_color $BLUE "Starting new feature: $1"
    
    # Ensure we're on develop
    git checkout develop
    git pull origin develop
    
    # Create feature branch
    git checkout -b "feature/$1"
    
    print_color $GREEN "Created feature/$1 branch from develop"
}

# Start a new fix branch
start_fix() {
    if [ -z "$1" ]; then
        print_color $RED "Usage: $0 start-fix <fix-description>"
        exit 1
    fi
    
    print_color $BLUE "Starting new fix: $1"
    
    # Determine base branch (master for critical, develop for regular)
    if [ "$2" = "critical" ]; then
        BASE="master"
        BRANCH_TYPE="hotfix"
    else
        BASE="develop"
        BRANCH_TYPE="fix"
    fi
    
    git checkout $BASE
    git pull origin $BASE
    
    # Create fix branch
    git checkout -b "$BRANCH_TYPE/$1"
    
    print_color $GREEN "Created $BRANCH_TYPE/$1 branch from $BASE"
}

# Finish current branch and merge to develop
finish_branch() {
    CURRENT_BRANCH=$(git branch --show-current)
    
    if [[ "$CURRENT_BRANCH" == "master" || "$CURRENT_BRANCH" == "develop" ]]; then
        print_color $RED "Cannot finish master or develop branch!"
        exit 1
    fi
    
    print_color $BLUE "Finishing branch: $CURRENT_BRANCH"
    
    # Update branch with latest develop
    git pull origin develop
    
    # Switch to develop and merge
    git checkout develop
    git merge --no-ff "$CURRENT_BRANCH" -m "Merge $CURRENT_BRANCH into develop"
    
    # Push changes
    git push origin develop
    
    # Delete local branch
    git branch -d "$CURRENT_BRANCH"
    
    print_color $GREEN "Successfully merged $CURRENT_BRANCH into develop"
}

# Create a release branch
start_release() {
    if [ -z "$1" ]; then
        print_color $RED "Usage: $0 start-release <version>"
        exit 1
    fi
    
    print_color $BLUE "Starting release $1"
    
    # Ensure we're on develop
    git checkout develop
    git pull origin develop
    
    # Create release branch
    git checkout -b "release/v$1"
    
    print_color $GREEN "Created release/v$1 branch from develop"
}

# Finish a release
finish_release() {
    if [ -z "$1" ]; then
        print_color $RED "Usage: $0 finish-release <version>"
        exit 1
    fi
    
    RELEASE_BRANCH="release/v$1"
    
    # Ensure we're on the release branch
    CURRENT_BRANCH=$(git branch --show-current)
    if [ "$CURRENT_BRANCH" != "$RELEASE_BRANCH" ]; then
        git checkout "$RELEASE_BRANCH"
    fi
    
    print_color $BLUE "Finishing release $1"
    
    # Merge to master
    git checkout master
    git merge --no-ff "$RELEASE_BRANCH" -m "Release v$1"
    
    # Tag the release
    git tag -a "v$1" -m "Release v$1"
    
    # Merge back to develop
    git checkout develop
    git merge --no-ff "$RELEASE_BRANCH" -m "Merge release v$1 into develop"
    
    # Push everything
    git push origin master --tags
    git push origin develop
    
    # Clean up
    git branch -d "$RELEASE_BRANCH"
    
    print_color $GREEN "Release v$1 completed and tagged"
}

# Show branch status
status() {
    print_color $YELLOW "=== Current Branch ==="
    git branch --show-current
    
    print_color $YELLOW "\n=== Recent Commits ==="
    git log --oneline -5
    
    print_color $YELLOW "\n=== Uncommitted Changes ==="
    git status --short
}

# Clean up merged branches
cleanup() {
    print_color $BLUE "Cleaning up merged branches..."
    
    # Delete merged feature/fix branches
    git branch --merged develop | grep -E "feature/|fix/|hotfix/" | grep -v "\*" | xargs -n 1 git branch -d
    
    print_color $GREEN "Cleanup complete"
}

# Help message
show_help() {
    print_color $YELLOW "AIiX Git Helper Script"
    echo ""
    echo "Usage: $0 <command> [args]"
    echo ""
    echo "Commands:"
    echo "  start-feature <name>    Start a new feature branch from develop"
    echo "  start-fix <desc>        Start a new fix branch (add 'critical' for hotfix)"
    echo "  finish-branch           Finish current branch and merge to develop"
    echo "  start-release <ver>     Create a release branch"
    echo "  finish-release <ver>    Complete a release (merge to master, tag)"
    echo "  status                  Show current Git status"
    echo "  cleanup                 Delete merged feature/fix branches"
    echo "  help                    Show this help message"
}

# Main command handler
case "$1" in
    "start-feature")
        start_feature "$2"
        ;;
    "start-fix")
        start_fix "$2" "$3"
        ;;
    "finish-branch")
        finish_branch
        ;;
    "start-release")
        start_release "$2"
        ;;
    "finish-release")
        finish_release "$2"
        ;;
    "status")
        status
        ;;
    "cleanup")
        cleanup
        ;;
    "help"|"")
        show_help
        ;;
    *)
        print_color $RED "Unknown command: $1"
        show_help
        exit 1
        ;;
esac