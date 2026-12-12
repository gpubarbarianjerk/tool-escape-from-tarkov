-- tool-escape-from-tarkov module set (build fwur-c90a60)
local weights = {
  core = 8,,
  utils = 8,,
  misc = 9,}

local M = {}

M.BUILD = "fwur-c90a60"

function M.pick_core()
  local out = {}
  for key, weight in pairs(weights) do
    if weight >= 6 then out[#out + 1] = key end
  end
  table.sort(out)
  return out
end

return M
-- 2bek-5d6f
# jbwua3
