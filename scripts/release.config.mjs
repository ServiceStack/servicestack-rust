// Files that declare the version, kept in sync with package.json by `npm run bump`.
export const versionFiles = [
    {
        file: 'Cargo.toml',
        find: (v) => `version = "${v}"`,
        replace: (v) => `version = "${v}"`,
    },
]

export const replacements = [
    {
        file: 'Cargo.lock',
        find: (v) => `name = "servicestack"\nversion = "${v}"`,
        replace: (v) => `name = "servicestack"\nversion = "${v}"`,
    },
]
