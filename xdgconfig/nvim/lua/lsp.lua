local plugin_dir = vim.fn.expand(os.getenv('XDG_DATA_HOME') .. '/nvim/lazy')

local lsps = {

        scala = {
                cmd = { 'metals' },
                filetypes = { 'scala' },
                root_markers = { '.scalafmt.conf' },
        },

        verilog = { cmd = { 'verible-verilog-ls' }, filetypes = { 'v', 'verilog' } },

        make = { filetypes = { 'make' }, cmd = { 'make-ls' }, root_markers = { 'Makefile' } },

        vhdl = {
                cmd = { 'vhdl_ls' },
                filetypes = { 'vhdl' },
                root_markers = { 'vhdl_ls.toml' },
        },

        typ = {
                cmd = { 'tinymist' },
                filetypes = { 'typst' },
                settings = {
                        formatterMode = 'typstyle',
                        exportPdf = 'onDocumentHasTitle',
                        outputPath = '$dir/target/$name',
                        lint = { enabled = true, when = 'onType' },
                        completion = { symbol = 'stepless' },
                },
        },

        lang = {
                cmd = { 'ltex-ls-plus' },
                filetypes = { 'typst' },
                settings = {
                        ltex = {
                                language = 'fr-CA',
                                disabledRules = {
                                        ['fr-CA'] = {
                                                'FRENCH_WHITESPACE',
                                                'WHITESPACE_RULE',
                                                'FR_SPELLING_RULE',
                                                'TIRET',
                                                'DOUBLES_ESPACES',
                                                'FLECHES',
                                                'PARENTHESES',
                                                'COMMA_PARENTHESIS_WHITESPACE',
                                        },
                                },
                        },
                },
                disable = true,
        },

        kt = {
                cmd = { 'kotlin-lsp' },
                filetypes = { 'kotlin' },
                root_markers = {
                        'settings.gradle.kts',
                        'settings.gradle',
                        'build.gradle',
                        'build.gradle.kts',
                },
                single_file_support = true,
        },

        zig = { cmd = { 'zls' }, filetypes = { 'zig' } },

        ty = {
                cmd = { 'ty', 'server' },
                filetypes = { 'python' },
                root_markers = { 'pyproject.toml', '.venv', 'venv' },
        },

        tex = {
                cmd = { 'texlab' },
                filetypes = { 'tex' },
        },
        ts = {
                cmd = { 'typescript-language-server', '--stdio' },
                filetypes = {
                        'typescript',
                        'typescriptreact',
                        'javascript',
                        'javascriptreact',
                },
                root_dir = vim.fs.dirname(vim.fs.find({ 'package.json' }, { upward = true })[1]),
        },
        lua = {
                cmd = { 'lua-language-server' },
                filetypes = { 'lua' },
                settings = {
                        Lua = {
                                runtime = { version = 'LuaJIT' },
                                diagnostics = { globals = { 'vim' } },
                                library = vim.api.nvim_get_runtime_file('', true),
                                workspace = {
                                        library = vim.tbl_extend(
                                                'force',
                                                vim.api.nvim_get_runtime_file('', true),
                                                { plugin_dir }
                                        ),
                                        checkThirdParty = false,
                                        ignoreDir = { plugin_dir },
                                },
                        },
                },
        },
        rs = {
                cmd = { 'rust-analyzer' },
                filetypes = { 'rust' },
                root_markers = { 'Cargo.toml' },
                settings = {
                        ['rust-analyzer'] = {
                                cargo = {
                                        features = {},
                                        allTargets = false,
                                },
                                check = { command = 'clippy', allTargets = false },
                                diagnostics = {
                                        styleLints = { enable = true },
                                        disabled = { 'inactive-code' },
                                },
                                imports = {
                                        granularity = { group = 'module' },
                                        preferNoStd = true,
                                },
                                inlayHints = {
                                        bindingModeHints = { enable = true },
                                        maxLength = nil,
                                },
                        },
                },
        },
        c = {
                cmd = { 'clangd' },
                filetypes = { 'c', 'cpp' },
                root_markers = { 'Makefile' },
        },
        sh = {
                cmd = { 'bash-language-server' },
                filetypes = { 'sh', 'bash' },
        },
        go = {
                cmd = { 'gopls' },
                filetypes = { 'go' },
        },

        Ruff = {
                cmd = { 'ruff', 'server' },
                settings = { lint = { unfixable = { 'F401' } } },
                filetypes = { 'python' },
        },
}

for name, config in pairs(lsps) do
        vim.lsp.enable(name, not config['disable'])
        if config['root_markers'] == nil then config['root_markers'] = {} end
        for _, marker in ipairs({ '.git', '.' }) do
                table.insert(config['root_markers'], marker)
        end
        vim.lsp.config(name, config)
end

local v = require('globals')
local pyfmt = v.pyfmt

vim.api.nvim_create_autocmd('BufWritePre', {
        pattern = '*.py',
        callback = function()
                if vim.g[pyfmt] ~= '' then
                        local buf = vim.api.nvim_get_current_buf()
                        local filepath = vim.api.nvim_buf_get_name(buf)

                        vim.cmd('write')

                        vim.fn.system({ 'ruff', 'check', '--fix', filepath })
                        vim.fn.system({ 'black', filepath })
                        vim.fn.system({ 'isort', filepath })

                        vim.cmd('edit!')
                end
        end,
})
