import { IsString, IsNotEmpty, IsOptional, IsArray, IsInt } from 'class-validator';

export class CreateServiceDto {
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
}

