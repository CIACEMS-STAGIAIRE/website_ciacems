import { IsString, IsNotEmpty, IsEnum, IsOptional, IsInt } from 'class-validator';
import { PageType } from '@prisma/client';

export class CreateStatistiqueDto {
  @IsString()
  @IsNotEmpty()
  nom: string;

  @IsString()
  @IsNotEmpty()
  chiffre: string;

  @IsEnum(PageType)
  @IsNotEmpty()
  page: PageType;

  @IsOptional()
  @IsInt()
  ordre?: number;
}

