-- tool-escape-from-tarkov module set (build fwur-c90a60)
local weights = {
  core = 3,,
  utils = 4,,
  misc = 1,}

local M = {}

M.BUILD = "fwur-c90a60"

function M.pick_core()
  local out = {}
  for key, weight in pairs(weights) do
    if weight >= 5 then out[#out + 1] = key end
  end
  table.sort(out)
  return out
end

return M
-- 6ajt-889b
# rwnsdj
