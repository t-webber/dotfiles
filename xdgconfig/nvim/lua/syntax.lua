local colours = require('colours')
local true_colours = colours['true_colours']

---------------------
--- Global syntax ---
---------------------

local function match(colour, pattern) vim.fn.matchadd(colour, pattern) end
local function synmatch(ident, colour, pattern)
        local n = ident .. colour
        vim.cmd('syntax clear ' .. n)
        vim.cmd(('syntax match %s /%s/ containedin=%s'):format(n, pattern, ident))
        vim.cmd(('highlight link %s %s'):format(n, colour))
end

local comment_char = { '-', '#', '/', '>', '<', '"' }

local function apply_pattern_colour(ch2)
        for name, value in pairs(true_colours) do
                if value[2] ~= 'b' then
                        local pat = ch2 .. value[2] .. ch2
                        local patt = ch2 .. value[2] .. '!' .. ch2
                        local pattt = ch2 .. value[2] .. ':' .. ch2
                        match(name, pat .. '.*$')
                        match('bg-' .. name, patt .. '.*$')
                        match('bg-' .. name, pattt .. '.*$')
                        match('Hide', pat .. ' ')
                        match('Hide', patt .. ' ')
                        match('bg-hide-' .. name, pat)
                        match('bg-hide-' .. name, patt)
                        match('bg-hide-' .. name, pattt)
                end
        end
end

local function apply_comment_colours(py)
        for _, ch in pairs(comment_char) do
                if not py or ch ~= '"' then
                        local ch2 = ch .. ch .. '*'
                        local ch4 = ch .. ch .. ch .. ch .. '*'
                        match('bg-hide-grey', '^\\s*' .. ch4)
                        match('bg-hide-grey', ch4 .. '$')
                        match('bg-hide-grey', 'password=.*$')
                        match('bg-hide-grey', 'psk=.*$')
                        match('bg-hide-grey', 'PSK=.*$')
                        if ch ~= '"' then apply_pattern_colour(ch2) end
                end
        end

        for _, seq in pairs({ '^<<<<<', '^>>>>>', '^=====' }) do
                match('bg-hide-truered', seq)
        end
end

local function y_all(py)
        vim.fn.clearmatches()
        apply_comment_colours(py)
end

local function checkbox_letters()
        local function p(c) return '^\\s*- \\[' .. c .. '\\].*$' end
        match('TodoChecked', p('x'))
        match('TodoPartial', p('\\.'))
        match('TodoHold', p('-'))
        match('TodoUnchecked', p(' '))
        for name, values in pairs(true_colours) do
                match(name, p(values[2]))
        end
end

local function y_todo()
        vim.fn.clearmatches()
        checkbox_letters()
        apply_comment_colours()
        match('Title', '^#.*$')
end

----------------------------
--- Apply y_* on BufRead ---
----------------------------

vim.filetype.add({
        extension = {
                todo = 'todo',
                raw = 'raw',
        },
})

local syntax_group = vim.api.nvim_create_augroup('syntax', { clear = true })

local events = {
        'BufRead',
        'BufNewFile',
        'BufWinEnter',
        'FileType',
        'WinEnter',
        'WinNew',
}

-- FileType, BufWinEnter
-- WinNew, WinEnter

vim.api.nvim_create_autocmd(events, {
        group = syntax_group,
        callback = function(a)
                local py = vim.bo.filetype == 'python'
                if not vim.list_contains({ 'raw', 'git' }) then y_all(py) end
                if vim.bo.filetype == 'markdown' then
                        y_todo()
                        match('green', '\\$[^\\$]*\\$')
                elseif vim.bo.filetype == 'todo' then
                        y_todo()
                --                 elseif vim.bo.filetype == 'git' then
                --                         synmatch('gitAdd', 'bg-hide-green', [[^+\ze\( \|$\)]])
                elseif vim.fn.expand('%:t') == 'output' then
                        match('cyan', '^.*$')
                        match('green', '^r#mod.*$')
                        match('yellow', '^\\[[a-z_A-Z0-9]*\\]')
                        match('yellow', '^:\\d*:\\d*: [^:]*:.*$')
                        match('red', '^:\\d*:\\d*: [^:]*:')
                        match('orange', '^ *\\d* | ')
                        --                 elseif vim.bo.filetype == 'NeogitStatus' then
                        --                         vim.api.nvim_set_hl(0, 'MyNormal', { fg = '#88c0d0' })
                        --                         vim.wo.winhighlight = ''
                        --                         vim.wo.winhighlight = 'Normal:MyNormal'
                        --                         vim.cmd('redraw!')
                end
        end,
})
