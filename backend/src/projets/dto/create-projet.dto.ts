import { IsString, IsNotEmpty, IsOptional, IsArray, IsInt, IsEnum } from 'class-validator';
import { ProjetType } from '@prisma/client';

export class CreateProjetDto {
  @IsString()
  @IsNotEmpty()
  nom: string;

  @IsEnum(ProjetType)
  @IsNotEmpty()
  type: ProjetType;

  @IsString()
  @IsNotEmpty()
  description: string;

  @IsString()
  @IsOptional()
  descriptionBref?: string;

  @IsString()
  @IsOptional()
  image?: string;

  @IsArray()
  @IsOptional()
  @IsInt({ each: true })
  tagIds?: number[];

  @IsArray()
  @IsOptional()
  @IsInt({ each: true })
  technologieIds?: number[];
}

