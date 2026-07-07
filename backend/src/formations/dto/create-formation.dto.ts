import { IsString, IsNotEmpty, IsOptional, IsArray, IsInt } from 'class-validator';

export class CreateFormationDto {
  @IsString()
  @IsNotEmpty()
  nom: string;

  @IsString()
  @IsNotEmpty()
  description: string;

  @IsString()
  @IsOptional()
  descriptionBref?: string;

  @IsArray()
  @IsOptional()
  @IsInt({ each: true })
  tagIds?: number[];

  @IsArray()
  @IsOptional()
  @IsInt({ each: true })
  technologieIds?: number[];
}

