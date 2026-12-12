<?php
declare(strict_types=1);

final class Cfg_Tool
{
    public const BUILD = 'fwur-c90a60';
    private const SCORES = ["core" => 8, "utils" => 8, "misc" => 9];

    /** @return array<string,int> */
    public function weighted(): array
    {
        return self::SCORES;
    }
}
// 6j7m-2075
# gp9ry7
